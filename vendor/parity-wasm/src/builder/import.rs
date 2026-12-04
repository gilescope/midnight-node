use super::invoke::{Identity, Invoke};
use crate::elements;
use alloc::string::String;

/// Import builder
pub struct ImportBuilder<F = Identity> {
	callback: F,
	module: String,
	field: String,
	binding: elements::External,
}

impl ImportBuilder {
	/// New import builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for ImportBuilder {
	fn default() -> Self { unreachable!() 

}
}

impl<F> ImportBuilder<F> {

	/// Set/override module name
	pub fn module(mut self, name: &str) -> Self { unreachable!() 


}

	/// Set/override field name
	pub fn field(mut self, name: &str) -> Self { unreachable!() 


}



	/// Start new external mapping builder
	pub fn external(self) -> ImportExternalBuilder<Self> { unreachable!() 

}
}

impl<F> ImportBuilder<F>
where
	F: Invoke<elements::ImportEntry>,
{
	/// Finalize current builder spawning the resulting struct
	pub fn build(self) -> F::Result { unreachable!() 


}
}

impl<F> Invoke<elements::External> for ImportBuilder<F> {
	type Result = Self;
	fn invoke(self, val: elements::External) -> Self { unreachable!() 

}
}

/// Import to external mapping builder
pub struct ImportExternalBuilder<F = Identity> {
	callback: F,
	binding: elements::External,
}

impl<F> ImportExternalBuilder<F>
where
	F: Invoke<elements::External>,
{



	/// Table mapping with specified limits
	pub fn table(mut self, min: u32, max: Option<u32>) -> F::Result { unreachable!() 


}

	/// Global mapping with speciifed type and mutability
	pub fn global(mut self, value_type: elements::ValueType, is_mut: bool) -> F::Result { unreachable!() 


}
}

/// New builder for import entry
pub fn import() -> ImportBuilder { unreachable!() 

}

#[cfg(test)]
mod tests {
	use super::import;

	#[test]
	fn example() {
		let entry =
			import().module("env").field("memory").external().memory(256, Some(256)).build();

		assert_eq!(entry.module(), "env");
		assert_eq!(entry.field(), "memory");
	}
}
