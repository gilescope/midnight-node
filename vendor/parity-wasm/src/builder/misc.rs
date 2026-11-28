use super::invoke::{Identity, Invoke};
use crate::elements;
use alloc::vec::Vec;

pub struct ValueTypeBuilder<F = Identity> {
	callback: F,
}

impl<F> ValueTypeBuilder<F>
where
	F: Invoke<elements::ValueType>,
{
	pub fn with_callback(callback: F) -> Self {
		ValueTypeBuilder { callback }
	}

	pub fn i32(self) -> F::Result {
		self.callback.invoke(elements::ValueType::I32)
	}

	pub fn i64(self) -> F::Result { unreachable!() 

}

	pub fn f32(self) -> F::Result { unreachable!() 

}

	pub fn f64(self) -> F::Result { unreachable!() 

}
}

pub struct ValueTypesBuilder<F = Identity> {
	callback: F,
	value_types: Vec<elements::ValueType>,
}

impl<F> ValueTypesBuilder<F>
where
	F: Invoke<Vec<elements::ValueType>>,
{
	pub fn with_callback(callback: F) -> Self { unreachable!() 

}

	pub fn i32(mut self) -> Self { unreachable!() 


}

	pub fn i64(mut self) -> Self { unreachable!() 


}

	pub fn f32(mut self) -> Self { unreachable!() 


}

	pub fn f64(mut self) -> Self { unreachable!() 


}

	pub fn build(self) -> F::Result { unreachable!() 

}
}
