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
	hit && /^version = / { split($0, q, "\""); v = q[2] }
	hit && /^checksum = / { split($0, q, "\""); print v, q[2]; exit }
	/^\[\[package\]\]/ { hit = 0 }
' "$lock")
[ -n "${checksum:-}" ] || { echo "prepare-wasmtime: no wasmtime checksum in $lock" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
crate=$work/wasmtime-$version.crate
# Let cargo download it (its retries, its cache); the checksum below still pins the bytes.
mkdir -p "$work/fetch/src"
: > "$work/fetch/src/lib.rs"
printf '%s\n' '[package]' 'name = "fetch-wasmtime"' 'version = "0.0.0"' 'edition = "2021"' \
	'[dependencies]' "wasmtime = { version = \"=$version\", default-features = false }" \
	> "$work/fetch/Cargo.toml"
cargo fetch -q --manifest-path "$work/fetch/Cargo.toml"
cached=$(ls "${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/"wasmtime-$version.crate" | head -1)
cp "$cached" "$crate"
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
