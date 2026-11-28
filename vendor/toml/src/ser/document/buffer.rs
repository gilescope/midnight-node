use toml_writer::TomlWrite as _;

use crate::alloc_prelude::*;

/// TOML Document serialization buffer
#[derive(Debug, Default)]
pub struct Buffer {
    tables: Vec<Option<Table>>,
}

impl Buffer {
    /// Initialize a new serialization buffer
    pub fn new() -> Self { unreachable!() 

}

    /// Reset the buffer for serializing another document
    pub fn clear(&mut self) { unreachable!() 

}

    pub(crate) fn root_table(&mut self) -> Table { unreachable!() 

}

    pub(crate) fn child_table(&mut self, parent: &mut Table, key: String) -> Table { unreachable!() 




}

    pub(crate) fn element_table(&mut self, parent: &mut Table, key: String) -> Table { unreachable!() 



}

    pub(crate) fn new_table(&mut self, key: Option<Vec<String>>) -> Table { unreachable!() 










}

    pub(crate) fn push(&mut self, table: Table) { unreachable!() 


}
}

impl core::fmt::Display for Buffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 













}
}

fn required_table(table: &Table) -> bool { unreachable!() 





}

#[derive(Clone, Debug)]
pub(crate) struct Table {
    key: Option<Vec<String>>,
    body: String,
    has_children: bool,
    array: bool,
    pos: usize,
}

impl Table {
    pub(crate) fn body_mut(&mut self) -> &mut String { unreachable!() 

}

    pub(crate) fn has_children(&mut self, yes: bool) { unreachable!() 

}
}

impl core::fmt::Display for Table {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 

























}
}
