use crate::{Encode, Section, SectionId, encode_section};
use alloc::vec::Vec;

/// An encoder for the tag section.
///
/// # Example
///
/// ```
/// use wasm_encoder::{Module, TagSection, TagType, TagKind};
///
/// let mut tags = TagSection::new();
/// tags.tag(TagType {
///     kind: TagKind::Exception,
///     func_type_idx: 0,
/// });
///
/// let mut module = Module::new();
/// module.section(&tags);
///
/// let wasm_bytes = module.finish();
/// ```
#[derive(Clone, Default, Debug)]
pub struct TagSection {
    bytes: Vec<u8>,
    num_added: u32,
}

impl TagSection {
    /// Create a new tag section encoder.
    pub fn new() -> Self { unreachable!() 

}

    /// The number of tags in the section.
    pub fn len(&self) -> u32 { unreachable!() 

}

    /// Determines if the section is empty.
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// Define a tag.
    pub fn tag(&mut self, tag_type: TagType) -> &mut Self { unreachable!() 



}
}

impl Encode for TagSection {
    fn encode(&self, sink: &mut Vec<u8>) { unreachable!() 

}
}

impl Section for TagSection {
    fn id(&self) -> u8 { unreachable!() 

}
}

/// Represents a tag kind.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagKind {
    /// The tag is an exception type.
    Exception = 0x0,
}

/// A tag's type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TagType {
    /// The kind of tag
    pub kind: TagKind,
    /// The function type this tag uses
    pub func_type_idx: u32,
}

impl Encode for TagType {
    fn encode(&self, sink: &mut Vec<u8>) { unreachable!() 


}
}
