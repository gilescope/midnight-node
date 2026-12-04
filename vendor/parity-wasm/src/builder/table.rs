use super::invoke::{Identity, Invoke};
use crate::elements;
use alloc::vec::Vec;

/// Table definition
#[derive(Debug, PartialEq, Default)]
pub struct TableDefinition {
	/// Minimum length
	pub min: u32,
	/// Maximum length, if any
	pub max: Option<u32>,
	/// Element segments, if any
	pub elements: Vec<TableEntryDefinition>,
}

/// Table elements entry definition
#[derive(Debug, PartialEq)]
pub struct TableEntryDefinition {
	/// Offset initialization expression
	pub offset: elements::InitExpr,
	/// Values of initialization
	pub values: Vec<u32>,
}

/// Table builder
pub struct TableBuilder<F = Identity> {
	callback: F,
	table: TableDefinition,
}

impl TableBuilder {
	/// New table builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for TableBuilder {
	fn default() -> Self { unreachable!() 

}
}

impl<F> TableBuilder<F>
where
	F: Invoke<TableDefinition>,
{




	/// Finalize current builder spawning resulting struct
	pub fn build(self) -> F::Result { unreachable!() 

}
}
