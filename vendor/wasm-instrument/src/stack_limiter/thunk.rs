#[cfg(not(features = "std"))]
use alloc::collections::BTreeMap as Map;
use alloc::vec::Vec;
use parity_wasm::

elements::{self, FunctionType}
;
#[cfg(features = "std")]
use std::collections::HashMap as Map;

use super::Context;

struct Thunk {
	signature: FunctionType,
	// Index in function space of this thunk.
	idx: Option<u32>,
	callee_stack_cost: u32,
}

























































































































