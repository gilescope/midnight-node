use alloc::borrow::Cow;
use alloc::vec::Vec;

use super::*;
use crate::{ExportKind, NameMap, SectionId, encoding_size};

/// Encoding for the `component-name` custom section which assigns
/// human-readable names to items within a component.
#[derive(Clone, Debug, Default)]
pub struct ComponentNameSection {
    bytes: Vec<u8>,
}

enum Subsection {
    Component,
    Decls,
}

impl ComponentNameSection {
    /// Creates a new blank `name` custom section.
    pub fn new() -> Self { unreachable!() 

}

    /// Appends a component name subsection to this section.
    ///
    /// This will indicate that the name of the entire component should be the
    /// `name` specified. Note that this should be encoded first before other
    /// subsections.
    pub fn component(&mut self, name: &str) { unreachable!() 



}

    /// Appends a decls name subsection to name core functions within the
    /// component.
    pub fn core_funcs(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name core tables within the
    /// component.
    pub fn core_tables(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name core memories within the
    /// component.
    pub fn core_memories(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name core globals within the
    /// component.
    pub fn core_globals(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name core tags within the
    /// component.
    pub fn core_tags(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name core types within the
    /// component.
    pub fn core_types(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name core modules within the
    /// component.
    pub fn core_modules(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name core instances within the
    /// component.
    pub fn core_instances(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name component functions within the
    /// component.
    pub fn funcs(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name component values within the
    /// component.
    pub fn values(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name component type within the
    /// component.
    pub fn types(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name components within the
    /// component.
    pub fn components(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a decls name subsection to name component instances within the
    /// component.
    pub fn instances(&mut self, names: &NameMap) { unreachable!() 

}

    /// Appends a raw subsection with the given id and data.
    pub fn raw(&mut self, id: u8, data: &[u8]) { unreachable!() 


}

    fn component_decls(&mut self, kind: u8, names: &NameMap) { unreachable!() 



}

    fn core_decls(&mut self, kind: u8, names: &NameMap) { unreachable!() 




}

    fn subsection_header(&mut self, id: Subsection, len: usize) { unreachable!() 


}

    /// Returns whether this section is empty, or nothing has been encoded.
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// View the encoded section as a CustomSection.
    pub fn as_custom<'a>(&'a self) -> CustomSection<'a> { unreachable!() 




}
}

impl Encode for ComponentNameSection {
    fn encode(&self, sink: &mut Vec<u8>) { unreachable!() 

}
}

impl ComponentSection for ComponentNameSection {
    fn id(&self) -> u8 { unreachable!() 

}
}
