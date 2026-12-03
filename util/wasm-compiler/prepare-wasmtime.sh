#!/usr/bin/env bash
# This file is part of midnight-node.
# Copyright (C) Midnight Foundation
# SPDX-License-Identifier: Apache-2.0
#
# Unpack the node's wasmtime into ./patched/wasmtime with patches/*.diff applied.
#
# The compiler needs the same wasmtime the node runs, built without `gc` and `threads` like the
# node's vendored copy: wasmtime refuses an artifact whose GC setting differs from the host's.
# Stock wasmtime only offers the setters that turn reference types and threads off when those
# features are compiled in, hence the patch.
#
# Usage: prepare-wasmtime.sh <node Cargo.lock>
# Reads wasmtime's version and checksum from the lockfile, so the crate bytes are the ones the
# node was resolved against.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
lock=$1

read -r version checksum < <(awk '
	/^name = "wasmtime"$/ { hit = 1; next }
	hit && /^version = / { gsub(/[" ]|version=/, ""); v = $0 }
	hit && /^checksum = / { gsub(/[" ]|checksum=/, ""); print v, $0; exit }
	/^\[\[package\]\]/ { hit = 0 }
' "$lock")
[ -n "${checksum:-}" ] || { echo "prepare-wasmtime: no wasmtime checksum in $lock" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
crate=$work/wasmtime-$version.crate
# Cargo's download cache first; the checksum below vouches for either source.
cached=$(ls "${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/"wasmtime-$version.crate" 2>/dev/null | head -1)
if [ -n "$cached" ]; then
	cp "$cached" "$crate"
else
	curl -fsSL --retry 3 -A "midnight-wasm-compiler-prepare" \
		"https://static.crates.io/crates/wasmtime/wasmtime-$version.crate" -o "$crate"
fi
got=$(sha256sum "$crate" | cut -d' ' -f1)
if [ "$got" != "$checksum" ]; then
	echo "prepare-wasmtime: wasmtime-$version.crate sha256 is $got, $lock pins $checksum" >&2
	exit 1
fi

rm -rf "$here/patched/wasmtime"
mkdir -p "$here/patched"
tar -xzf "$crate" -C "$work"
mv "$work/wasmtime-$version" "$here/patched/wasmtime"
for p in "$here"/patches/wasmtime-*.diff; do
	patch -s -p1 -d "$here/patched/wasmtime" < "$p"
done
echo "prepare-wasmtime: wasmtime $version, $(ls "$here"/patches/wasmtime-*.diff | wc -l) patch(es)"
