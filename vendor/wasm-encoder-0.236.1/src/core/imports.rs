use crate::{
    CORE_FUNCTION_SORT, CORE_GLOBAL_SORT, CORE_MEMORY_SORT, CORE_TABLE_SORT, CORE_TAG_SORT, Encode,
    GlobalType, MemoryType, Section, SectionId, TableType, TagType, encode_section,
};
use alloc::vec::Vec;

/// The type of an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityType {
    /// A function type.
    ///
    /// The value is an index into the types section.
    Function(u32),
    /// A table type.
    Table(TableType),
    /// A memory type.
    Memory(MemoryType),
    /// A global type.
    Global(GlobalType),
    /// A tag type.
    ///
    /// This variant is used with the exception handling proposal.
    Tag(TagType),
}

impl Encode for EntityType {
    fn encode(&self, sink: &mut Vec<u8>) { unreachable!() 






















}
}

impl From<TableType> for EntityType {
    fn from(t: TableType) -> Self { unreachable!() 

}
}

impl From<MemoryType> for EntityType {
    fn from(t: MemoryType) -> Self { unreachable!() 

}
}

impl From<GlobalType> for EntityType {
    fn from(t: GlobalType) -> Self { unreachable!() 

}
}

impl From<TagType> for EntityType {
    fn from(t: TagType) -> Self { unreachable!() 

}
}

/// An encoder for the import section of WebAssembly modules.
///
/// # Example
///
/// ```rust
/// use wasm_encoder::{MemoryType, Module, ImportSection};
///
/// let mut imports = ImportSection::new();
/// imports.import(
///     "env",
///     "memory",
///     MemoryType {
///         minimum: 1,
///         maximum: None,
///         memory64: false,
///         shared: false,
///         page_size_log2: None,
///     }
/// );
///
/// let mut module = Module::new();
/// module.section(&imports);
///
/// let bytes = module.finish();
/// ```
#[derive(Clone, Debug, Default)]
pub struct ImportSection {
    bytes: Vec<u8>,
    num_added: u32,
}

impl ImportSection {
    /// Create a new import section encoder.
    pub fn new() -> Self { unreachable!() 

}

    /// The number of imports in the section.
    pub fn len(&self) -> u32 { unreachable!() 

}

    /// Determines if the section is empty.
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// Define an import in the import section.
    pub fn import(&mut self, module: &str, field: &str, ty: impl Into<EntityType>) -> &mut Self { unreachable!() 





}
}

impl Encode for ImportSection {
    fn encode(&self, sink: &mut Vec<u8>) { unreachable!() 

}
}

impl Section for ImportSection {
    fn id(&self) -> u8 { unreachable!() 

}
}
