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

use sc_executor_common::{error::WasmError, runtime_blob::RuntimeBlob};
use std::io::{Read, Write};

const USAGE: &str = "usage: midnight-wasm-compiler --instantiation-strategy \
	<pooling-cow|recreate-cow|pooling|recreate> [--stack-limit <logical_max>,<native_stack_max>] \
	[--canonicalize-nans] [--parallel-compilation] [--multi-value] [--bulk-memory] \
	[--reference-types] [--simd] < runtime.wasm > runtime.cwasm";

fn parse(mut args: impl Iterator<Item = String>) -> Result<Semantics, String> {
	let mut strategy = None;
	let mut semantics = Semantics::default();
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

/// The compile-relevant part of `sc_executor_wasmtime::Semantics`.
#[derive(Default)]
struct Semantics {
	instantiation_strategy: InstantiationStrategy,
	deterministic_stack_limit: Option<DeterministicStackLimit>,
	canonicalize_nans: bool,
	parallel_compilation: bool,
	wasm_multi_value: bool,
	wasm_bulk_memory: bool,
	wasm_reference_types: bool,
	wasm_simd: bool,
}

#[derive(Default, Clone, Copy)]
enum InstantiationStrategy {
	#[default]
	PoolingCopyOnWrite,
	RecreateInstanceCopyOnWrite,
	Pooling,
	RecreateInstance,
}

struct DeterministicStackLimit {
	logical_max: u32,
	native_stack_max: u32,
}

/// `sc_executor_wasmtime::prepare_runtime_artifact`, which this tool used to call. That crate turns
/// on wasmtime's `gc` and `threads`; the node's wasmtime has neither, and wasmtime refuses an
/// artifact whose GC setting differs from the host's.
fn prepare_runtime_artifact(mut blob: RuntimeBlob, semantics: &Semantics) -> Result<Vec<u8>, WasmError> {
	if let Some(DeterministicStackLimit { logical_max, .. }) = semantics.deterministic_stack_limit {
		blob = blob.inject_stack_depth_metering(logical_max)?;
	}
	// Memory becomes an export so wasmtime creates it, which instance pooling requires.
	blob.convert_memory_import_into_export()?;
	blob.clear_memory_max_limit()?;

	let engine = wasmtime::Engine::new(&config(semantics))
		.map_err(|e| WasmError::Other(format!("cannot create the engine: {e:#}")))?;
	engine
		.precompile_module(&blob.serialize())
		.map_err(|e| WasmError::Other(format!("cannot precompile module: {e:#}")))
}

/// sc-executor-wasmtime's `common_config` at the node's polkadot-sdk tag, minus the profiler.
/// Drift is loud: the node rejects an artifact built with settings other than its own.
fn config(semantics: &Semantics) -> wasmtime::Config {
	let mut config = wasmtime::Config::new();
	config.cranelift_opt_level(wasmtime::OptLevel::SpeedAndSize);
	config.cranelift_nan_canonicalization(semantics.canonicalize_nans);

	// wasmtime 0.35 lowered the default from 1 MiB, which broke a parachain; keep 1 MiB.
	let native_stack_max = semantics
		.deterministic_stack_limit
		.as_ref()
		.map_or(1024 * 1024, |limit| limit.native_stack_max);
	config.max_wasm_stack(native_stack_max as usize);
	config.parallel_compilation(semantics.parallel_compilation);

	config.wasm_reference_types(semantics.wasm_reference_types);
	config.wasm_simd(semantics.wasm_simd);
	config.wasm_relaxed_simd(semantics.wasm_simd);
	config.wasm_bulk_memory(semantics.wasm_bulk_memory);
	config.wasm_multi_value(semantics.wasm_multi_value);
	config.wasm_multi_memory(false);
	config.wasm_threads(false);
	config.wasm_memory64(false);
	config.wasm_tail_call(false);
	config.wasm_extended_const(false);

	let (use_pooling, use_cow) = match semantics.instantiation_strategy {
		InstantiationStrategy::PoolingCopyOnWrite => (true, true),
		InstantiationStrategy::Pooling => (true, false),
		InstantiationStrategy::RecreateInstanceCopyOnWrite => (false, true),
		InstantiationStrategy::RecreateInstance => (false, false),
	};
	config.memory_init_cow(use_cow);
	config.memory_guaranteed_dense_image_size(u64::MAX);

	if use_pooling {
		const WASM_PAGE_SIZE: usize = 65536;
		const MAX_WASM_PAGES: usize = 0x10000;
		const MAX_INSTANCE_COUNT: u32 = 64;
		let mut pooling = wasmtime::PoolingAllocationConfig::default();
		pooling
			.max_unused_warm_slots(4)
			.max_core_instance_size(512 * 1024)
			.table_elements(8192)
			.max_memory_size(MAX_WASM_PAGES * WASM_PAGE_SIZE)
			.total_tables(MAX_INSTANCE_COUNT)
			.total_memories(MAX_INSTANCE_COUNT)
			.total_core_instances(MAX_INSTANCE_COUNT);
		config.allocation_strategy(wasmtime::InstanceAllocationStrategy::Pooling(pooling));
	}
	config
}

fn run() -> Result<(), String> {
	let semantics = parse(std::env::args().skip(1)).map_err(|e| format!("{e}\n{USAGE}"))?;
	let mut wasm = Vec::new();
	std::io::stdin()
		.read_to_end(&mut wasm)
		.map_err(|e| format!("cannot read wasm from stdin: {e}"))?;
	let blob = RuntimeBlob::uncompress_if_needed(&wasm)
		.map_err(|e| format!("stdin is not a wasm runtime ({} bytes read): {e}", wasm.len()))?;
	let artifact = prepare_runtime_artifact(blob, &semantics)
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
