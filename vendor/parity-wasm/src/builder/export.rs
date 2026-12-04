use super::invoke::{Identity, Invoke};
use crate::elements;
use alloc::string::String;

/// Export entry builder
pub struct ExportBuilder<F = Identity> {
	callback: F,
	field: String,
	binding: elements::Internal,
}

impl ExportBuilder {
	/// New export builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for ExportBuilder {
	fn default() -> Self { unreachable!() 

}
}

impl<F> ExportBuilder<F> {

	/// Set the field name of the export entry
	pub fn field(mut self, field: &str) -> Self { unreachable!() 


}


}

impl<F> ExportBuilder<F>
where
	F: Invoke<elements::ExportEntry>,
{
	/// Finalize export entry builder spawning the resulting struct
	pub fn build(self) -> F::Result { unreachable!() 

}
}

impl<F> Invoke<elements::Internal> for ExportBuilder<F> {
	type Result = Self;
	fn invoke(self, val: elements::Internal) -> Self { unreachable!() 

}
}

/// Internal mapping builder for export entry
pub struct ExportInternalBuilder<F = Identity> {
	callback: F,
	binding: elements::Internal,
}

impl<F> ExportInternalBuilder<F>
where
	F: Invoke<elements::Internal>,
{



	/// Map to table
	pub fn table(mut self, index: u32) -> F::Result { unreachable!() 


}

	/// Map to global
	pub fn global(mut self, index: u32) -> F::Result { unreachable!() 


}
}

/// New builder for export entry
pub fn export() -> ExportBuilder { unreachable!() 

}

#[cfg(test)]
mod tests {
	use super::export;

	#[test]
	fn example() {
		let entry = export().field("memory").internal().memory(0).build();
		assert_eq!(entry.field(), "memory");
	}
}
