use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};

use crate::fast_hash_map::FastHashMap;
use crate::frame::FrameFlags;
use crate::resource_table::ResourceIndex;
use crate::serialization_helpers::SerializableSingleValueColumn;
use crate::thread_string_table::ThreadInternalStringIndex;

#[derive(Debug, Clone, Default)]
pub struct FuncTable {
    names: Vec<ThreadInternalStringIndex>,
    resources: Vec<Option<ResourceIndex>>,
    flags: Vec<FrameFlags>,
    func_name_and_resource_and_flags_to_func_index:
        FastHashMap<(ThreadInternalStringIndex, Option<ResourceIndex>, FrameFlags), usize>,
    contains_js_function: bool,
}

impl FuncTable {
    pub fn new() -> Self { unreachable!() 

}

    pub fn index_for_func(
        &mut self,
        name: ThreadInternalStringIndex,
        resource: Option<ResourceIndex>,
        flags: FrameFlags,
    ) -> FuncIndex { unreachable!() 














}

    pub fn contains_js_function(&self) -> bool { unreachable!() 

}
}

#[derive(Debug, Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct FuncIndex(u32);

impl Serialize for FuncIndex {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { unreachable!() 

}
}

impl Serialize for FuncTable {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { unreachable!() 




















}
}

struct SerializableFuncTableResourceColumn<'a>(&'a [Option<ResourceIndex>]);

impl<'a> Serialize for SerializableFuncTableResourceColumn<'a> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { unreachable!() 








}
}

pub struct SerializableFlagColumn<'a>(&'a [FrameFlags], FrameFlags);

impl<'a> Serialize for SerializableFlagColumn<'a> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { unreachable!() 





}
}
