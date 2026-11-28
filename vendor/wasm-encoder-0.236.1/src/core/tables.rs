use crate::{ConstExpr, Encode, RefType, Section, SectionId, ValType, encode_section};
use alloc::vec::Vec;

/// An encoder for the table section.
///
/// Table sections are only supported for modules.
///
/// # Example
///
/// ```
/// use wasm_encoder::{Module, TableSection, TableType, RefType};
///
/// let mut tables = TableSection::new();
/// tables.table(TableType {
///     element_type: RefType::FUNCREF,
///     minimum: 128,
///     maximum: None,
///     table64: false,
///     shared: false,
/// });
///
/// let mut module = Module::new();
/// module.section(&tables);
///
/// let wasm_bytes = module.finish();
/// ```
#[derive(Clone, Default, Debug)]
pub struct TableSection {
    bytes: Vec<u8>,
    num_added: u32,
}

impl TableSection {
    /// Construct a new table section encoder.
    pub fn new() -> Self { unreachable!() 

}

    /// The number of tables in the section.
    pub fn len(&self) -> u32 { unreachable!() 

}

    /// Determines if the section is empty.
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// Define a table.
    pub fn table(&mut self, table_type: TableType) -> &mut Self { unreachable!() 



}

    /// Define a table with an explicit initialization expression.
    ///
    /// Note that this is part of the function-references proposal.
    pub fn table_with_init(&mut self, table_type: TableType, init: &ConstExpr) -> &mut Self { unreachable!() 






}
}

impl Encode for TableSection {
    fn encode(&self, sink: &mut Vec<u8>) { unreachable!() 

}
}

impl Section for TableSection {
    fn id(&self) -> u8 { unreachable!() 

}
}

/// A table's type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TableType {
    /// The table's element type.
    pub element_type: RefType,
    /// Whether or not this is a 64-bit table.
    pub table64: bool,
    /// Minimum size, in elements, of this table
    pub minimum: u64,
    /// Maximum size, in elements, of this table
    pub maximum: Option<u64>,
    /// Whether this table is shared or not.
    ///
    /// This is included the shared-everything-threads proposal.
    pub shared: bool,
}

impl TableType {
    /// Returns the type used to index this table.
    pub fn index_type(&self) -> ValType { unreachable!() 





}
}

impl Encode for TableType {
    fn encode(&self, sink: &mut Vec<u8>) { unreachable!() 


















}
}
