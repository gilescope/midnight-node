use super::invoke::{Identity, Invoke};
use crate::elements;
use alloc::vec::Vec;

/// Memory definition struct
#[derive(Debug, PartialEq)]
pub struct MemoryDefinition {
	/// Minimum memory size
	pub min: u32,
	/// Maximum memory size
	pub max: Option<u32>,
	/// Memory data segments (static regions)
	pub data: Vec<MemoryDataDefinition>,
}

/// Memory static region entry definition
#[derive(Debug, PartialEq)]
pub struct MemoryDataDefinition {
	/// Segment initialization expression for offset
	pub offset: elements::InitExpr,
	/// Raw bytes of static region
	pub values: Vec<u8>,
}

/// Memory and static regions builder
pub struct MemoryBuilder<F = Identity> {
	callback: F,
	memory: MemoryDefinition,
}

impl MemoryBuilder {
	/// New memory builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for MemoryBuilder {
	fn default() -> Self { unreachable!() 

}
}

impl<F> MemoryBuilder<F>
where
	F: Invoke<MemoryDefinition>,
{




	/// Finalize current builder, spawning resulting struct
	pub fn build(self) -> F::Result { unreachable!() 

}
}

impl Default for MemoryDefinition {
	fn default() -> Self { unreachable!() 

}
}
