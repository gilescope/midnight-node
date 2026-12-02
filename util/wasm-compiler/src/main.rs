// This file is part of midnight-node.
// Copyright (C) Midnight Foundation
// SPDX-License-Identifier: Apache-2.0
// Licensed under the Apache License, Version 2.0 (the "License");
// You may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! `midnight-wasm-compiler`: wasm on stdin, wasmtime artifact on stdout.
//!
//! The node hands every runtime it is about to execute to this program and loads what comes
//! back. Flags carry the compile-relevant part of the executor's `Semantics`; they are produced
//! by `sc_executor_wasmtime::compiler` on the node side and must stay in step with it.

use sc_executor_common::{runtime_blob::RuntimeBlob, wasm_runtime::HeapAllocStrategy};
use sc_executor_wasmtime::{DeterministicStackLimit, InstantiationStrategy, Semantics};
use std::io::{Read, Write};

const USAGE: &str = "usage: midnight-wasm-compiler --instantiation-strategy \
	<pooling-cow|recreate-cow|pooling|recreate> [--stack-limit <logical_max>,<native_stack_max>] \
	[--canonicalize-nans] [--parallel-compilation] [--multi-value] [--bulk-memory] \
	[--reference-types] [--simd] < runtime.wasm > runtime.cwasm";

fn parse(mut args: impl Iterator<Item = String>) -> Result<Semantics, String> {
	let mut strategy = None;
	let mut semantics = Semantics {
		// Overwritten below; a strategy is mandatory.
		instantiation_strategy: InstantiationStrategy::PoolingCopyOnWrite,
		deterministic_stack_limit: None,
		canonicalize_nans: false,
		parallel_compilation: false,
		// Only read when a module is instantiated, never when it is compiled.
		heap_alloc_strategy: HeapAllocStrategy::Dynamic { maximum_pages: None },
		wasm_multi_value: false,
		wasm_bulk_memory: false,
		wasm_reference_types: false,
		wasm_simd: false,
	};
	while let Some(arg) = args.next() {
		let mut value = |flag: &str| args.next().ok_or(format!("{flag} needs a value"));
		match arg.as_str() {
			"--instantiation-strategy" => {
				let name = value("--instantiation-strategy")?;
				strategy = Some(match name.as_str() {
					"pooling-cow" => InstantiationStrategy::PoolingCopyOnWrite,
					"recreate-cow" => InstantiationStrategy::RecreateInstanceCopyOnWrite,
					"pooling" => InstantiationStrategy::Pooling,
					"recreate" => InstantiationStrategy::RecreateInstance,
					_ => return Err(format!("unknown instantiation strategy `{name}`")),
				});
			},
			"--stack-limit" => {
				let pair = value("--stack-limit")?;
				let limit = pair.split_once(',').and_then(|(logical, native)| {
					Some(DeterministicStackLimit {
						logical_max: logical.parse().ok()?,
						native_stack_max: native.parse().ok()?,
					})
				});
				let expected = "expected <logical_max>,<native_stack_max>";
				semantics.deterministic_stack_limit =
					Some(limit.ok_or(format!("--stack-limit `{pair}`: {expected}"))?);
			},
			"--canonicalize-nans" => semantics.canonicalize_nans = true,
			"--parallel-compilation" => semantics.parallel_compilation = true,
			"--multi-value" => semantics.wasm_multi_value = true,
			"--bulk-memory" => semantics.wasm_bulk_memory = true,
			"--reference-types" => semantics.wasm_reference_types = true,
			"--simd" => semantics.wasm_simd = true,
			_ => return Err(format!("unknown argument `{arg}`")),
		}
	}
	semantics.instantiation_strategy = strategy.ok_or("--instantiation-strategy is required")?;
	Ok(semantics)
}

fn run() -> Result<(), String> {
	let semantics = parse(std::env::args().skip(1)).map_err(|e| format!("{e}\n{USAGE}"))?;
	let mut wasm = Vec::new();
	std::io::stdin()
		.read_to_end(&mut wasm)
		.map_err(|e| format!("cannot read wasm from stdin: {e}"))?;
	let blob = RuntimeBlob::uncompress_if_needed(&wasm)
		.map_err(|e| format!("stdin is not a wasm runtime ({} bytes read): {e}", wasm.len()))?;
	let artifact = sc_executor_wasmtime::prepare_runtime_artifact(blob, &semantics)
		.map_err(|e| format!("compilation failed: {e}"))?;
	std::io::stdout()
		.write_all(&artifact)
		.map_err(|e| format!("cannot write the artifact: {e}"))
}

fn main() {
	if let Err(e) = run() {
		eprintln!("midnight-wasm-compiler: {e}");
		std::process::exit(1);
	}
}
