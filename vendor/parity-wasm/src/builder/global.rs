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




}

impl<F> GlobalBuilder<F>
where
	F: Invoke<elements::GlobalEntry>,
{
	/// Finalize current builder spawning resulting struct
	pub fn build(self) -> F::Result { unreachable!() 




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
