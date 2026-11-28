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

use crate::{
	host_functions::{virtualization as host_fn, CompiledModule, ExecBuffer, ExecStatus},
	CompileStatus, ExecError, ExecResult, InstanceId, InstantiateError, MemoryError, ModuleError,
	ModuleId,
};

/// A compiled module handle.
pub struct Module(ModuleId);

impl Module {
	/// Compile a module from raw bytes.
	///
	/// If `identifier` is `Some` and a module is already cached under it, no compilation
	/// occurs and [`CompileStatus::Cached`] is returned. Otherwise the bytes are compiled,
	/// cached under `identifier` if supplied, and [`CompileStatus::Compiled`] is returned.
	///
	/// A `Cached` result means the call was cheap; a `Compiled` result means real work was
	/// done. Callers should weight accordingly.
	pub fn from_bytes(
		bytes: &[u8],
		identifier: Option<&[u8]>,
	) -> Result<(Self, CompileStatus), ModuleError> { unreachable!() 


}

	/// Look up a previously compiled module by `identifier`.
	///
	/// Returns `Err(ModuleError::NotCached)` if no module is cached under `identifier`.
	/// This is a pure cache lookup — no storage access, no compilation — so the call is
	/// cheap and never reads from the trie. Use [`Module::from_storage_key`] if you want
	/// the host to fall back to a storage read on miss.
	pub fn lookup(identifier: &[u8]) -> Result<Self, ModuleError> { unreachable!() 

}

	/// Compile (or fetch from cache) a module whose program bytes live at `storage_key`.
	///
	/// The `storage_key` is also used as the cache identifier. Pass an empty `child_trie` to
	/// read from the main state trie. On a cache hit returns [`CompileStatus::Cached`]
	/// (cheap); on a miss the host reads from storage and compiles, returning
	/// [`CompileStatus::Compiled`].
	pub fn from_storage_key(
		storage_key: &[u8],
		child_trie: &[u8],
	) -> Result<(Self, CompileStatus), ModuleError> { unreachable!() 



}

	pub fn instantiate(&self) -> Result<Instance, InstantiateError> { unreachable!() 

}
}

/// An idle virtualization instance.
pub struct Instance(InstanceId);

impl Drop for Instance {
	fn drop(&mut self) { unreachable!() 

}
}

impl core::fmt::Debug for Instance {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 

}
}

impl Instance {
	pub fn prepare(self, function: &[u8]) -> Result<Execution, (Self, ExecError)> { unreachable!() 








}
}

/// A prepared or suspended virtualization execution.
pub struct Execution(InstanceId);

impl Drop for Execution {
	fn drop(&mut self) { unreachable!() 

}
}

impl Execution {
	pub fn run(self, gas_left: i64, a0: u64) -> ExecResult<Instance, Self> { unreachable!() 




























}

	pub fn read_memory(&mut self, offset: u32, dest: &mut [u8]) -> Result<(), MemoryError> { unreachable!() 

}

	pub fn write_memory(&mut self, offset: u32, src: &[u8]) -> Result<(), MemoryError> { unreachable!() 

}
}
