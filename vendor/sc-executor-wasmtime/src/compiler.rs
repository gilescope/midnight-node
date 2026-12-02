// This file is part of Substrate.

// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Out-of-process compilation of a runtime to native code.
//!
//! The node links wasmtime's runtime only. Turning wasm into machine code is the job of a
//! separate executable, so the compiler (cranelift and what it pulls in) is not part of the
//! node, and a compiler fault on hostile wasm stays in a child process.
//!
//! Protocol: the wasm goes to the child on stdin, the wasmtime artifact comes back on stdout,
//! diagnostics on stderr. The compile-relevant part of [`Semantics`] travels as flags, so both
//! sides build the same engine configuration; wasmtime rejects an artifact built for another.

use crate::runtime::{DeterministicStackLimit, InstantiationStrategy, Semantics};
use sc_executor_common::{error::WasmError, runtime_blob::RuntimeBlob};
use std::{
	io::Write,
	path::PathBuf,
	process::{Command, Stdio},
};

/// Environment variable naming the compiler executable; overrides the default lookup.
pub const COMPILER_ENV: &str = "MIDNIGHT_WASM_COMPILER";
/// File name looked for next to the running executable.
pub const COMPILER_NAME: &str = "midnight-wasm-compiler";

fn locate() -> Result<PathBuf, WasmError> {
	if let Some(path) = std::env::var_os(COMPILER_ENV) {
		return Ok(path.into());
	}
	let exe = std::env::current_exe()
		.map_err(|e| WasmError::Other(format!("cannot locate the running executable: {e}")))?;
	let sibling = exe.with_file_name(COMPILER_NAME);
	if sibling.is_file() {
		return Ok(sibling);
	}
	Err(WasmError::Other(format!(
		"wasm compiler not found: expected `{}`; install `{COMPILER_NAME}` next to the node \
		 binary or set {COMPILER_ENV} to its path",
		sibling.display(),
	)))
}

/// The flags that reproduce `semantics` in the compiler process.
fn flags(semantics: &Semantics) -> Vec<String> {
	let strategy = match semantics.instantiation_strategy {
		InstantiationStrategy::PoolingCopyOnWrite => "pooling-cow",
		InstantiationStrategy::RecreateInstanceCopyOnWrite => "recreate-cow",
		InstantiationStrategy::Pooling => "pooling",
		InstantiationStrategy::RecreateInstance => "recreate",
	};
	let mut flags = vec!["--instantiation-strategy".to_string(), strategy.to_string()];
	if let Some(DeterministicStackLimit { logical_max, native_stack_max }) =
		semantics.deterministic_stack_limit
	{
		flags.extend(["--stack-limit".to_string(), format!("{logical_max},{native_stack_max}")]);
	}
	for (on, flag) in [
		(semantics.canonicalize_nans, "--canonicalize-nans"),
		(semantics.parallel_compilation, "--parallel-compilation"),
		(semantics.wasm_multi_value, "--multi-value"),
		(semantics.wasm_bulk_memory, "--bulk-memory"),
		(semantics.wasm_reference_types, "--reference-types"),
		(semantics.wasm_simd, "--simd"),
	] {
		if on {
			flags.push(flag.to_string());
		}
	}
	flags
}

/// Compile `blob` with the external compiler and return the wasmtime artifact.
pub(crate) fn compile(blob: RuntimeBlob, semantics: &Semantics) -> Result<Vec<u8>, WasmError> {
	let compiler = locate()?;
	let wasm = blob.serialize();
	let mut child = Command::new(&compiler)
		.args(flags(semantics))
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.map_err(|e| {
			WasmError::Other(format!("cannot start wasm compiler `{}`: {e}", compiler.display()))
		})?;
	let mut stdin = child.stdin.take().expect("stdin was requested as piped; qed");
	// Feed the wasm from its own thread: the child may start writing before it has read it all.
	let output = std::thread::scope(|scope| {
		let feeder = scope.spawn(move || stdin.write_all(&wasm));
		let output = child.wait_with_output();
		(feeder.join(), output)
	});
	let (fed, output) = output;
	let output = output.map_err(|e| {
		WasmError::Other(format!("wasm compiler `{}` did not finish: {e}", compiler.display()))
	})?;
	if !output.status.success() {
		return Err(WasmError::Other(format!(
			"wasm compiler `{}` failed ({}): {}",
			compiler.display(),
			output.status,
			String::from_utf8_lossy(&output.stderr).trim(),
		)));
	}
	match fed {
		Ok(Ok(())) => {},
		Ok(Err(e)) => return Err(WasmError::Other(format!("cannot send wasm to the compiler: {e}"))),
		Err(_) => return Err(WasmError::Other("the thread feeding the wasm compiler panicked".into())),
	}
	if output.stdout.is_empty() {
		return Err(WasmError::Other(format!(
			"wasm compiler `{}` exited successfully but produced no artifact",
			compiler.display(),
		)));
	}
	Ok(output.stdout)
}
