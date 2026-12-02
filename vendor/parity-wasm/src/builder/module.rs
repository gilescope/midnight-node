use super::{
	code::{self, FunctionBuilder, SignaturesBuilder},
	data, export, global, import,
	invoke::{Identity, Invoke},
	memory::{self, MemoryBuilder},
	table::{self, TableBuilder},
};
use crate::elements;
use alloc::vec::Vec;

/// Module builder
pub struct ModuleBuilder<F = Identity> {
	callback: F,
	module: ModuleScaffold,
}

/// Location of the internal module function
pub struct CodeLocation {
	/// Location (index in 'functions' section) of the signature
	pub signature: u32,
	/// Location (index in the 'code' section) of the body
	pub body: u32,
}

#[derive(Default, PartialEq)]
struct ModuleScaffold {
	pub types: elements::TypeSection,
	pub import: elements::ImportSection,
	pub functions: elements::FunctionSection,
	pub table: elements::TableSection,
	pub memory: elements::MemorySection,
	pub global: elements::GlobalSection,
	pub export: elements::ExportSection,
	pub start: Option<u32>,
	pub element: elements::ElementSection,
	pub code: elements::CodeSection,
	pub data: elements::DataSection,
	pub other: Vec<elements::Section>,
}

impl From<elements::Module> for ModuleScaffold {
	fn from(module: elements::Module) -> Self { unreachable!() 



































































}
}

impl From<ModuleScaffold> for elements::Module {
	fn from(module: ModuleScaffold) -> Self { unreachable!() 















































}
}

impl ModuleBuilder {
	/// New empty module builder
	pub fn new() -> Self { unreachable!() 

}
}

impl Default for ModuleBuilder {
	fn default() -> Self { unreachable!() 

}
}

impl<F> ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	/// New module builder with bound callback
	pub fn with_callback(callback: F) -> Self { unreachable!() 

}

	/// Builder from raw module
	pub fn with_module(mut self, module: elements::Module) -> Self { unreachable!() 


}

	/// Fill module with sections from iterator
	pub fn with_sections<I>(mut self, sections: I) -> Self
	where
		I: IntoIterator<Item = elements::Section>,
	{ unreachable!() 


}

	/// Add additional section
	pub fn with_section(mut self, section: elements::Section) -> Self { unreachable!() 


}

	/// Binds to the type section, creates additional types when required
	pub fn with_signatures(mut self, bindings: code::SignatureBindings) -> Self { unreachable!() 


}

	/// Push stand-alone function definition, creating sections, signature and code blocks
	/// in corresponding sections.
	/// `FunctionDefinition` can be build using `builder::function` builder
	pub fn push_function(&mut self, func: code::FunctionDefinition) -> CodeLocation { unreachable!() 















}

	/// Push linear memory region
	pub fn push_memory(&mut self, mut memory: memory::MemoryDefinition) -> u32 { unreachable!() 











}

	/// Push table
	pub fn push_table(&mut self, mut table: table::TableDefinition) -> u32 { unreachable!() 











}

	/// Push global.
	pub fn push_global(&mut self, global: elements::GlobalEntry) -> u32 { unreachable!() 



}

	fn resolve_type_ref(&mut self, signature: code::Signature) -> u32 { unreachable!() 














}

	/// Push one function signature, returning it's calling index.
	/// Can create corresponding type in type section.
	pub fn push_signature(&mut self, signature: code::Signature) -> u32 { unreachable!() 

}

	/// Push signatures in the module, returning corresponding indices of pushed signatures
	pub fn push_signatures(&mut self, signatures: code::SignatureBindings) -> Vec<u32> { unreachable!() 

}

	/// Push import entry to module. Note that this does not update calling indices in
	/// function bodies.
	pub fn push_import(&mut self, import: elements::ImportEntry) -> u32 { unreachable!() 





}

	/// Push export entry to module.
	pub fn push_export(&mut self, export: elements::ExportEntry) -> u32 { unreachable!() 


}

	/// Add new function using dedicated builder
	pub fn function(self) -> FunctionBuilder<Self> { unreachable!() 

}

	/// Add new linear memory using dedicated builder
	pub fn memory(self) -> MemoryBuilder<Self> { unreachable!() 

}

	/// Add new table using dedicated builder
	pub fn table(self) -> TableBuilder<Self> { unreachable!() 

}

	/// Define functions section
	pub fn functions(self) -> SignaturesBuilder<Self> { unreachable!() 

}

	/// With inserted export entry
	pub fn with_export(mut self, entry: elements::ExportEntry) -> Self { unreachable!() 


}

	/// With inserted import entry
	pub fn with_import(mut self, entry: elements::ImportEntry) -> Self { unreachable!() 


}

	/// Import entry builder
	/// # Examples
	/// ```
	/// use parity_wasm::builder::module;
	///
	/// let module = module()
	///    .import()
	///        .module("env")
	///        .field("memory")
	///        .external().memory(256, Some(256))
	///        .build()
	///    .build();
	///
	/// assert_eq!(module.import_section().expect("import section to exist").entries().len(), 1);
	/// ```
	pub fn import(self) -> import::ImportBuilder<Self> { unreachable!() 

}

	/// With global variable
	pub fn with_global(mut self, global: elements::GlobalEntry) -> Self { unreachable!() 


}

	/// With table
	pub fn with_table(mut self, table: elements::TableType) -> Self { unreachable!() 


}

	/// Export entry builder
	/// # Examples
	/// ```
	/// use parity_wasm::builder::module;
	/// use parity_wasm::elements::Instruction::*;
	///
	/// let module = module()
	///    .global()
	///         .value_type().i32()
	///         .init_expr(I32Const(0))
	///         .build()
	///    .export()
	///        .field("_zero")
	///        .internal().global(0)
	///        .build()
	///    .build();
	///
	/// assert_eq!(module.export_section().expect("export section to exist").entries().len(), 1);
	/// ```
	pub fn export(self) -> export::ExportBuilder<Self> { unreachable!() 

}

	/// Glboal entry builder
	/// # Examples
	/// ```
	/// use parity_wasm::builder::module;
	/// use parity_wasm::elements::Instruction::*;
	///
	/// let module = module()
	///    .global()
	///         .value_type().i32()
	///         .init_expr(I32Const(0))
	///         .build()
	///    .build();
	///
	/// assert_eq!(module.global_section().expect("global section to exist").entries().len(), 1);
	/// ```
	pub fn global(self) -> global::GlobalBuilder<Self> { unreachable!() 

}

	/// Add data segment to the builder
	pub fn with_data_segment(mut self, segment: elements::DataSegment) -> Self { unreachable!() 


}

	/// Data entry builder
	pub fn data(self) -> data::DataSegmentBuilder<Self> { unreachable!() 

}

	/// Build module (final step)
	pub fn build(self) -> F::Result { unreachable!() 

}
}

impl<F> Invoke<elements::FunctionSection> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, section: elements::FunctionSection) -> Self { unreachable!() 

}
}

impl<F> Invoke<code::SignatureBindings> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, bindings: code::SignatureBindings) -> Self { unreachable!() 

}
}

impl<F> Invoke<code::FunctionDefinition> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, def: code::FunctionDefinition) -> Self { unreachable!() 



}
}

impl<F> Invoke<memory::MemoryDefinition> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, def: memory::MemoryDefinition) -> Self { unreachable!() 



}
}

impl<F> Invoke<table::TableDefinition> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, def: table::TableDefinition) -> Self { unreachable!() 



}
}

impl<F> Invoke<elements::ImportEntry> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, entry: elements::ImportEntry) -> Self::Result { unreachable!() 

}
}

impl<F> Invoke<elements::ExportEntry> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, entry: elements::ExportEntry) -> Self::Result { unreachable!() 

}
}

impl<F> Invoke<elements::GlobalEntry> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, entry: elements::GlobalEntry) -> Self::Result { unreachable!() 

}
}

impl<F> Invoke<elements::DataSegment> for ModuleBuilder<F>
where
	F: Invoke<elements::Module>,
{
	type Result = Self;

	fn invoke(self, segment: elements::DataSegment) -> Self { unreachable!() 

}
}

/// Start new module builder
/// # Examples
///
/// ```
/// use parity_wasm::builder;
///
/// let module = builder::module()
///     .function()
///         .signature().param().i32().build()
///         .body().build()
///         .build()
///     .build();
///
/// assert_eq!(module.type_section().expect("type section to exist").types().len(), 1);
/// assert_eq!(module.function_section().expect("function section to exist").entries().len(), 1);
/// assert_eq!(module.code_section().expect("code section to exist").bodies().len(), 1);
/// ```
pub fn module() -> ModuleBuilder { unreachable!() 

}

/// Start builder to extend existing module
pub fn from_module(module: elements::Module) -> ModuleBuilder { unreachable!() 

}

#[cfg(test)]
mod tests {

	use super::module;
	use crate::elements;

	#[test]
	fn smoky() {
		let module = module().build();
		assert_eq!(module.sections().len(), 0);
	}

	#[test]
	fn functions() {
		let module = module()
			.function()
			.signature()
			.param()
			.i32()
			.build()
			.body()
			.build()
			.build()
			.build();

		assert_eq!(module.type_section().expect("type section to exist").types().len(), 1);
		assert_eq!(
			module.function_section().expect("function section to exist").entries().len(),
			1
		);
		assert_eq!(module.code_section().expect("code section to exist").bodies().len(), 1);
	}

	#[test]
	fn export() {
		let module = module().export().field("call").internal().func(0).build().build();

		assert_eq!(module.export_section().expect("export section to exist").entries().len(), 1);
	}

	#[test]
	fn global() {
		let module = module()
			.global()
			.value_type()
			.i64()
			.mutable()
			.init_expr(elements::Instruction::I64Const(5))
			.build()
			.build();

		assert_eq!(module.global_section().expect("global section to exist").entries().len(), 1);
	}

	#[test]
	fn data() {
		let module = module()
			.data()
			.offset(elements::Instruction::I32Const(16))
			.value(vec![0u8, 15, 10, 5, 25])
			.build()
			.build();

		assert_eq!(module.data_section().expect("data section to exist").entries().len(), 1);
	}

	#[test]
	fn reuse_types() {
		let module = module()
			.function()
			.signature()
			.param()
			.i32()
			.build()
			.body()
			.build()
			.build()
			.function()
			.signature()
			.param()
			.i32()
			.build()
			.body()
			.build()
			.build()
			.build();

		assert_eq!(module.type_section().expect("type section failed").types().len(), 1);
	}
}
