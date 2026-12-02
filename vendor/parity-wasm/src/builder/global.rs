use super::{
	invoke::{Identity, Invoke},
	misc::ValueTypeBuilder,
};

use crate::elements;

/// Global builder
pub struct GlobalBuilder<F = Identity> {
	callback: F,
	value_type: elements::ValueType,
	is_mutable: bool,
	init_expr: elements::InitExpr,
}

impl GlobalBuilder {
	/// New global builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for GlobalBuilder {
	fn default() -> Self { unreachable!() 

}
}

impl<F> GlobalBuilder<F> {
	/// New global builder with callback (in chained context)
	pub fn with_callback(callback: F) -> Self { unreachable!() 






}

	/// Set/override resulting global type
	pub fn with_type(mut self, value_type: elements::ValueType) -> Self { unreachable!() 


}

	/// Set mutabilty to true
	pub fn mutable(mut self) -> Self { unreachable!() 


}

	/// Set initialization expression instruction for this global (`end` instruction will be added automatically)
	pub fn init_expr(mut self, instruction: elements::Instruction) -> Self { unreachable!() 


}

	/// Start value type builder
	pub fn value_type(self) -> ValueTypeBuilder<Self> { unreachable!() 

}
}

impl<F> GlobalBuilder<F>
where
	F: Invoke<elements::GlobalEntry>,
{
	/// Finalize current builder spawning resulting struct
	pub fn build(self) -> F::Result { unreachable!() 




}
}

impl<F> Invoke<elements::ValueType> for GlobalBuilder<F> {
	type Result = Self;
	fn invoke(self, the_type: elements::ValueType) -> Self { unreachable!() 

}
}

/// New builder for export entry
pub fn global() -> GlobalBuilder { unreachable!() 

}

#[cfg(test)]
mod tests {
	use super::global;
	use crate::elements;

	#[test]
	fn example() {
		let entry = global().value_type().i32().build();
		assert_eq!(entry.global_type().content_type(), elements::ValueType::I32);
		assert!(!entry.global_type().is_mutable());
	}
}
