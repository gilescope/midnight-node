// This file is part of Substrate.

// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Shared test driver for the virtualization forwarder API.
//!
//! The cases exercised here only use the public [`Module`] / [`Instance`] / [`Execution`]
//! surface, so they can be invoked from two distinct contexts:
//!
//! - **Runtime-side**, compiled into `sc-runtime-test` and dispatched through the wasm executor —
//!   this exercises the full host-function FFI round-trip.
//! - **Host-side**, invoked as a regular `#[test]` from `sc-virtualization` — this exercises the
//!   native dispatch path with no wasm involved.
//!
//! Entry point: [`run`]. Tests that need pre-populated externalities (e.g. the storage
//! fallback path of `Module::from_storage_key`) live as standalone host-only `#[test]`s
//! in `sc-virtualization` rather than here.

use crate::{ExecError, ExecResult, Execution, Instance, Module, ModuleError};

/// Default gas budget used by every test driver.
pub const GAS_MAX: i64 = i64::MAX;

/// Run every test that uses only the public forwarder API.
///
/// Exported as a regular function so it can be invoked from both:
/// - the runtime (compiled into `sc-runtime-test`) — exercises the wasm/forwarder path end-to-end,
///   including the host-function FFI;
/// - native host tests (in `sc-virtualization`) — exercises the host-side dispatch directly.
///
/// Tests that need pre-populated externalities (storage fallback for `compile_from_storage_key`)
/// can't run from a runtime context and live as standalone `#[test]`s in `sc-virtualization`.
///
/// The `program` needs to be set to `sp_virtualization_test_fixture::binary()`. It can't be
/// hard coded because when this crate is compiled into a runtime the binary is not available.
/// Instead, we pass it as an argument to the runtime exported function.
pub fn run(program: &[u8]) { unreachable!() 











}

/// The result of running a program to completion.
pub enum RunResult {
	/// Execution finished normally. The idle instance is returned for reuse.
	Ok(Instance),
	/// A syscall handler signalled exit.
	Exit,
	/// Execution returned an error.
	Err(ExecError),
}

/// Drives the prepare/run loop calling `handler` for each syscall.
///
/// The closure receives `(execution, syscall_symbol, a0, a1, a2, a3, a4, a5)` and returns
/// `Ok(return_value)` to resume or `Err(())` to signal exit (trap).
pub fn run_loop(
	mut execution: Execution,
	gas_left: &mut i64,
	mut handler: impl FnMut(&mut Execution, &[u8], u64, u64, u64, u64, u64, u64) -> Result<u64, ()>,
) -> RunResult { unreachable!() 
































}

/// The standard syscall handler for the test fixture.
///
/// Captures `counter` from the caller; memory access goes through the `&mut Execution` passed
/// on each invocation.
pub fn make_handler<'a>(
	counter: &'a mut u64,
) -> impl FnMut(&mut Execution, &[u8], u64, u64, u64, u64, u64, u64) -> Result<u64, ()> + 'a {
	move |execution, syscall_symbol, a0, _a1, _a2, _a3, _a4, _a5| match syscall_symbol {
		b"read_counter" => {
			let buf = counter.to_le_bytes();
			execution.write_memory(a0 as u32, buf.as_ref()).unwrap();
			Ok(1)
		},
		b"increment_counter" => {
			let mut buf = [0u8; 8];
			execution.read_memory(a0 as u32, buf.as_mut()).unwrap();
			*counter += u64::from_le_bytes(buf);
			Ok(2u64 << 56)
		},
		b"exit" => Err(()),
		_ => panic!("unknown syscall: {:?}", syscall_symbol),
	}
}

/// Checks memory access and user state functionality.
fn counter_start_at_0(program: &[u8]) { unreachable!() 







}

/// Checks memory access and user state functionality.
fn counter_start_at_7(program: &[u8]) { unreachable!() 







}

/// Makes sure user state is persistent between calls into the same instance.
fn counter_multiple_calls(program: &[u8]) { unreachable!() 















}

/// Check the correct status is returned when hitting an `unimp` instruction.
fn panic_works(program: &[u8]) { unreachable!() 







}

/// Check that setting exit in a host function aborts the execution.
fn exit_works(program: &[u8]) { unreachable!() 







}

/// Increment the counter in an endless loop until we run out of gas.
fn run_out_of_gas_works(program: &[u8]) { unreachable!() 








}

/// Call same function with different gas limits and make sure they consume the same amount of gas.
fn gas_consumption_works(program: &[u8]) { unreachable!() 


















}

/// Make sure that globals are reset for a new instance.
fn memory_reset_on_instantiate(program: &[u8]) { unreachable!() 













}

/// Make sure globals are not reset between multiple calls into the same instance.
fn memory_persistent(program: &[u8]) { unreachable!() 















}

/// Calls a function that spawns another instance where it calls the `counter` entry point.
fn counter_in_subcall(program: &[u8]) { unreachable!() 

































}

/// Storage key not in cache and no code in storage returns NotFound.
fn from_storage_key_not_found(_program: &[u8]) { unreachable!() 


}
