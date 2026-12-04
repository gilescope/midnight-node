use super::{
	invoke::{Identity, Invoke},
	misc::{ValueTypeBuilder, ValueTypesBuilder},
};
use crate::elements;
use alloc::vec::Vec;

/// Signature template description
pub enum Signature {
	TypeReference(u32),
	Inline(elements::FunctionType),
}

/// Signature builder
pub struct SignatureBuilder<F = Identity> {
	callback: F,
	signature: elements::FunctionType,
}

impl SignatureBuilder {
	/// New signature builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for SignatureBuilder {
	fn default() -> Self { unreachable!() 

}
}
impl<F> SignatureBuilder<F>
where
	F: Invoke<elements::FunctionType>,
{




	/// Start build multiple arguments
	pub fn params(self) -> ValueTypesBuilder<Self> { unreachable!() 

}




	/// Start building multiple results
	pub fn results(self) -> ValueTypeBuilder<Self> { unreachable!() 

}

	/// Finish current builder
	pub fn build(self) -> F::Result { unreachable!() 

}

}

impl<F, I> Invoke<I> for SignatureBuilder<F>
where
	F: Invoke<elements::FunctionType>,
	I: IntoIterator<Item = elements::ValueType>,
{
	type Result = Self;

	fn invoke(self, args: I) -> Self { unreachable!() 

}
}

impl<F> Invoke<elements::ValueType> for SignatureBuilder<F>
where
	F: Invoke<elements::FunctionType>,
{
	type Result = Self;

	fn invoke(self, arg: elements::ValueType) -> Self { unreachable!() 

}
}

/// Type (signature) reference builder (for function/import/indirect call)
pub struct TypeRefBuilder<F = Identity> {
	callback: F,
	type_ref: u32,
}

impl<F> TypeRefBuilder<F>
where
	F: Invoke<u32>,
{


	/// Finish current builder
	pub fn build(self) -> F::Result { unreachable!() 

}
}

/// Multiple signatures builder
pub struct SignaturesBuilder<F = Identity> {
	callback: F,
	section: Vec<Signature>,
}

impl SignaturesBuilder {
	/// New empty functions section builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for SignaturesBuilder {
	fn default() -> Self { unreachable!() 

}
}

impl<F> SignaturesBuilder<F> {


}

impl<F> SignaturesBuilder<F>
where
	F: Invoke<SignatureBindings>,
{
	/// Start building new signature with dedicated builder
	pub fn signature(self) -> SignatureBuilder<Self> { unreachable!() 

}
}

impl<F> Invoke<elements::FunctionType> for SignaturesBuilder<F> {
	type Result = Self;

	fn invoke(self, signature: elements::FunctionType) -> Self { unreachable!() 

}
}

impl<F> Invoke<u32> for SignaturesBuilder<F> {
	type Result = Self;

	fn invoke(self, type_ref: u32) -> Self { unreachable!() 

}
}

impl<F> SignaturesBuilder<F>
where
	F: Invoke<elements::FunctionSection>,
{
	/// Finalize builder spawning element
	pub fn build(self) -> F::Result { unreachable!() 









}
}

/// Signature bindings
pub type SignatureBindings = Vec<Signature>;

impl<F> SignaturesBuilder<F>
where
	F: Invoke<SignatureBindings>,
{
	/// Bind signature list
	pub fn bind(self) -> F::Result { unreachable!() 

}
}

/// Function body (code) builder
pub struct FuncBodyBuilder<F = Identity> {
	callback: F,
	body: elements::FuncBody,
}

impl<F> FuncBodyBuilder<F> {
}

impl<F> FuncBodyBuilder<F>
where
	F: Invoke<elements::FuncBody>,
{



	/// Finish current builder spawning resulting struct
	pub fn build(self) -> F::Result { unreachable!() 

}
}

/// Function definition (extended structure to specify function entirely, incl. signature, mainness and code)
pub struct FunctionDefinition {
	/// Is this function is start function
	pub is_main: bool,
	/// Signature description
	pub signature: Signature,
	/// Body (code) of the function
	pub code: elements::FuncBody,
}

impl Default for FunctionDefinition {
	fn default() -> Self { unreachable!() 





}
}

/// Function definition builder
pub struct FunctionBuilder<F = Identity> {
	callback: F,
	func: FunctionDefinition,
}

impl FunctionBuilder {
	/// New function builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for FunctionBuilder {
	fn default() -> Self { unreachable!() 

}
}

impl<F> FunctionBuilder<F>
where
	F: Invoke<FunctionDefinition>,
{


	/// Start signature builder of the function
	pub fn signature(self) -> SignatureBuilder<Self> { unreachable!() 

}


	/// Start code (body) builder
	pub fn body(self) -> FuncBodyBuilder<Self> { unreachable!() 

}


	/// Finalize current builder spawning resulting struct in the callback
	pub fn build(self) -> F::Result { unreachable!() 

}
}

impl<F> Invoke<elements::FunctionType> for FunctionBuilder<F>
where
	F: Invoke<FunctionDefinition>,
{
	type Result = Self;

	fn invoke(self, signature: elements::FunctionType) -> Self { unreachable!() 

}
}

impl<F> Invoke<u32> for FunctionBuilder<F>
where
	F: Invoke<FunctionDefinition>,
{
	type Result = Self;

	fn invoke(self, type_ref: u32) -> Self { unreachable!() 

}
}

impl<F> Invoke<elements::FuncBody> for FunctionBuilder<F>
where
	F: Invoke<FunctionDefinition>,
{
	type Result = Self;

	fn invoke(self, body: elements::FuncBody) -> Self::Result { unreachable!() 

}
}

/// New builder of signature list
pub fn signatures() -> SignaturesBuilder { unreachable!() 

}

/// New signature builder
pub fn signature() -> SignatureBuilder { unreachable!() 

}

/// New builder of function (signature & body)
pub fn function() -> FunctionBuilder { unreachable!() 

}

#[cfg(test)]
mod tests {

	use super::{function, signatures};
	use crate::elements;

	#[test]
	fn example() {
		let result = signatures().type_ref().val(1).build().build();

		assert_eq!(result.entries().len(), 1);

		let result = signatures()
			.signature()
			.param()
			.i32()
			.param()
			.i32()
			.result()
			.i64()
			.build()
			.bind();

		assert_eq!(result.len(), 1);
	}

	#[test]
	fn func_example() {
		let func = function()
			.signature()
			.param()
			.i32()
			.result()
			.i32()
			.build()
			.body()
			.with_instructions(elements::Instructions::empty())
			.build()
			.build();

		assert_eq!(func.code.locals().len(), 0);
		assert_eq!(func.code.code().elements().len(), 1);
	}

	#[test]
	fn func_example_multi_result() {
		let func = function()
			.signature()
			.param()
			.i32()
			.result()
			.i32()
			.result()
			.i32()
			.build()
			.body()
			.with_instructions(elements::Instructions::empty())
			.build()
			.build();

		assert_eq!(func.code.locals().len(), 0);
		assert_eq!(func.code.code().elements().len(), 1);
	}
}
