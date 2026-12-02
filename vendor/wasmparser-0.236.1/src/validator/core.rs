//! State relating to validating a WebAssembly module.
//!

mod canonical;
pub(crate) use canonical::InternRecGroup;

use self::arc::MaybeOwned;
use super::{
    check_max, combine_type_sizes,
    operators::{OperatorValidator, OperatorValidatorAllocations, ty_to_str},
    types::{CoreTypeId, EntityType, RecGroupId, TypeAlloc, TypeList},
};
#[cfg(feature = "simd")]
use crate::VisitSimdOperator;
use crate::{
    BinaryReaderError, ConstExpr, Data, DataKind, Element, ElementKind, ExternalKind, FrameKind,
    FrameStack, FuncType, Global, GlobalType, HeapType, MemoryType, RecGroup, RefType, Result,
    SubType, Table, TableInit, TableType, TagType, TypeRef, UnpackedIndex, ValType, VisitOperator,
    WasmFeatures, WasmModuleResources, limits::*,
};
use crate::{CompositeInnerType, prelude::*};
use alloc::sync::Arc;
use core::mem;

pub(crate) struct ModuleState {
    /// Internal state that is incrementally built-up for the module being
    /// validated. This houses type information for all wasm items, like
    /// functions. Note that this starts out as a solely owned `Arc<T>` so we can
    /// get mutable access, but after we get to the code section this is never
    /// mutated to we can clone it cheaply and hand it to sub-validators.
    pub module: arc::MaybeOwned<Module>,

    const_expr_allocs: OperatorValidatorAllocations,

    /// When parsing the code section, represents the current index in the section.
    code_section_index: Option<usize>,
}

impl ModuleState {
    pub fn new(features: WasmFeatures) -> ModuleState { unreachable!() 





}

    pub fn next_code_index_and_type(&mut self) -> (u32, u32) { unreachable!() 










}

    pub fn add_global(
        &mut self,
        mut global: Global,
        types: &TypeList,
        offset: usize,
    ) -> Result<()> { unreachable!() 





}

    pub fn add_table(
        &mut self,
        mut table: Table<'_>,
        types: &TypeList,
        offset: usize,
    ) -> Result<()> { unreachable!() 





















}

    pub fn add_data_segment(&mut self, data: Data, types: &TypeList, offset: usize) -> Result<()> { unreachable!() 


















}

    pub fn add_element_segment(
        &mut self,
        mut e: Element,
        types: &TypeList,
        offset: usize,
    ) -> Result<()> { unreachable!() 




































































}

    fn check_const_expr(
        &mut self,
        expr: &ConstExpr<'_>,
        expected_ty: ValType,
        types: &TypeList,
    ) -> Result<()> { unreachable!() 













































































































































































































































































}
}

#[derive(Debug)]
pub(crate) struct Module {
    // This is set once the code section starts.
    // `WasmModuleResources` implementations use the snapshot to
    // enable parallel validation of functions.
    pub snapshot: Option<Arc<TypeList>>,
    // Stores indexes into the validator's types list.
    pub types: Vec<CoreTypeId>,
    pub tables: Vec<TableType>,
    pub memories: Vec<MemoryType>,
    pub globals: Vec<GlobalType>,
    pub element_types: Vec<RefType>,
    pub data_count: Option<u32>,
    // Stores indexes into `types`.
    pub functions: Vec<u32>,
    pub tags: Vec<CoreTypeId>,
    pub function_references: Set<u32>,
    pub imports: IndexMap<(String, String), Vec<EntityType>>,
    pub exports: IndexMap<String, EntityType>,
    pub type_size: u32,
    num_imported_globals: u32,
    num_imported_functions: u32,
    features: WasmFeatures,
}

impl Module {
    pub fn new(features: WasmFeatures) -> Self { unreachable!() 


















}

    pub(crate) fn add_types(
        &mut self,
        rec_group: RecGroup,
        types: &mut TypeAlloc,
        offset: usize,
        check_limit: bool,
    ) -> Result<()> { unreachable!() 










}

    pub fn add_import(
        &mut self,
        mut import: crate::Import,
        types: &TypeList,
        offset: usize,
    ) -> Result<()> { unreachable!() 











































}

    pub fn add_export(
        &mut self,
        name: &str,
        ty: EntityType,
        offset: usize,
        check_limit: bool,
        types: &TypeList,
    ) -> Result<()> { unreachable!() 
























}

    pub fn add_function(&mut self, type_index: u32, types: &TypeList, offset: usize) -> Result<()> { unreachable!() 



}

    pub fn add_memory(&mut self, ty: MemoryType, offset: usize) -> Result<()> { unreachable!() 



}

    pub fn add_tag(&mut self, ty: TagType, types: &TypeList, offset: usize) -> Result<()> { unreachable!() 



}

    fn sub_type_at<'a>(&self, types: &'a TypeList, idx: u32, offset: usize) -> Result<&'a SubType> { unreachable!() 


}

    fn func_type_at<'a>(
        &self,
        type_index: u32,
        types: &'a TypeList,
        offset: usize,
    ) -> Result<&'a FuncType> { unreachable!() 








}

    pub fn check_type_ref(
        &self,
        type_ref: &mut TypeRef,
        types: &TypeList,
        offset: usize,
    ) -> Result<EntityType> { unreachable!() 






















}

    fn check_table_type(&self, ty: &mut TableType, types: &TypeList, offset: usize) -> Result<()> { unreachable!() 






































}

    fn check_memory_type(&self, ty: &MemoryType, offset: usize) -> Result<()> { unreachable!() 



















































}

    #[cfg(feature = "component-model")]
    pub(crate) fn imports_for_module_type(
        &self,
        offset: usize,
    ) -> Result<IndexMap<(String, String), EntityType>> { unreachable!() 















}

    fn check_value_type(&self, ty: &mut ValType, offset: usize) -> Result<()> { unreachable!() 









}

    fn check_ref_type(&self, ty: &mut RefType, offset: usize) -> Result<()> { unreachable!() 







}

    fn check_heap_type(&self, ty: &mut HeapType, offset: usize) -> Result<()> { unreachable!() 
















}

    fn check_tag_type(&self, ty: &TagType, types: &TypeList, offset: usize) -> Result<()> { unreachable!() 











}

    fn check_global_type(
        &self,
        ty: &mut GlobalType,
        types: &TypeList,
        offset: usize,
    ) -> Result<()> { unreachable!() 














}

    fn check_limits<T>(&self, initial: T, maximum: Option<T>, offset: usize) -> Result<()>
    where
        T: Into<u64>,
    { unreachable!() 









}

    pub fn max_tables(&self) -> usize { unreachable!() 





}

    pub fn max_memories(&self) -> usize { unreachable!() 





}

    pub fn export_to_entity_type(
        &mut self,
        export: &crate::Export,
        offset: usize,
    ) -> Result<EntityType> { unreachable!() 


































}

    pub fn get_func_type<'a>(
        &self,
        func_idx: u32,
        types: &'a TypeList,
        offset: usize,
    ) -> Result<&'a FuncType> { unreachable!() 







}

    fn global_at(&self, idx: u32, offset: usize) -> Result<&GlobalType> { unreachable!() 







}

    fn table_at(&self, idx: u32, offset: usize) -> Result<&TableType> { unreachable!() 







}

    fn memory_at(&self, idx: u32, offset: usize) -> Result<&MemoryType> { unreachable!() 







}
}

impl InternRecGroup for Module {
    fn features(&self) -> &WasmFeatures { unreachable!() 

}

    fn add_type_id(&mut self, id: CoreTypeId) { unreachable!() 

}

    fn type_id_at(&self, idx: u32, offset: usize) -> Result<CoreTypeId> { unreachable!() 




}

    fn types_len(&self) -> u32 { unreachable!() 

}
}

struct OperatorValidatorResources<'a> {
    module: &'a mut MaybeOwned<Module>,
    types: &'a TypeList,
}

impl WasmModuleResources for OperatorValidatorResources<'_> {
    fn table_at(&self, at: u32) -> Option<TableType> { unreachable!() 

}

    fn memory_at(&self, at: u32) -> Option<MemoryType> { unreachable!() 

}

    fn tag_at(&self, at: u32) -> Option<&FuncType> { unreachable!() 


}

    fn global_at(&self, at: u32) -> Option<GlobalType> { unreachable!() 

}

    fn sub_type_at(&self, at: u32) -> Option<&SubType> { unreachable!() 


}

    fn sub_type_at_id(&self, at: CoreTypeId) -> &SubType { unreachable!() 

}

    fn type_id_of_function(&self, at: u32) -> Option<CoreTypeId> { unreachable!() 


}

    fn type_index_of_function(&self, at: u32) -> Option<u32> { unreachable!() 

}

    fn check_heap_type(&self, t: &mut HeapType, offset: usize) -> Result<()> { unreachable!() 

}

    fn top_type(&self, heap_type: &HeapType) -> HeapType { unreachable!() 

}

    fn element_type_at(&self, at: u32) -> Option<RefType> { unreachable!() 

}

    fn is_subtype(&self, a: ValType, b: ValType) -> bool { unreachable!() 

}

    fn is_shared(&self, ty: RefType) -> bool { unreachable!() 

}

    fn element_count(&self) -> u32 { unreachable!() 

}

    fn data_count(&self) -> Option<u32> { unreachable!() 

}

    fn is_function_referenced(&self, idx: u32) -> bool { unreachable!() 

}
}

/// The implementation of [`WasmModuleResources`] used by
/// [`Validator`](crate::Validator).
#[derive(Debug)]
pub struct ValidatorResources(pub(crate) Arc<Module>);

impl WasmModuleResources for ValidatorResources {
    fn table_at(&self, at: u32) -> Option<TableType> { unreachable!() 

}

    fn memory_at(&self, at: u32) -> Option<MemoryType> { unreachable!() 

}

    fn tag_at(&self, at: u32) -> Option<&FuncType> { unreachable!() 






}

    fn global_at(&self, at: u32) -> Option<GlobalType> { unreachable!() 

}

    fn sub_type_at(&self, at: u32) -> Option<&SubType> { unreachable!() 



}

    fn sub_type_at_id(&self, at: CoreTypeId) -> &SubType { unreachable!() 


}

    fn type_id_of_function(&self, at: u32) -> Option<CoreTypeId> { unreachable!() 


}

    fn type_index_of_function(&self, at: u32) -> Option<u32> { unreachable!() 

}

    fn check_heap_type(&self, t: &mut HeapType, offset: usize) -> Result<()> { unreachable!() 

}

    fn top_type(&self, heap_type: &HeapType) -> HeapType { unreachable!() 

}

    fn element_type_at(&self, at: u32) -> Option<RefType> { unreachable!() 

}

    fn is_subtype(&self, a: ValType, b: ValType) -> bool { unreachable!() 

}

    fn is_shared(&self, ty: RefType) -> bool { unreachable!() 

}

    fn element_count(&self) -> u32 { unreachable!() 

}

    fn data_count(&self) -> Option<u32> { unreachable!() 

}

    fn is_function_referenced(&self, idx: u32) -> bool { unreachable!() 

}
}

const _: () = {
    const fn assert_send<T: Send>() {}

    // Assert that `ValidatorResources` is Send so function validation
    // can be parallelizable
    assert_send::<ValidatorResources>();
};

mod arc {
    use alloc::sync::Arc;
    use core::ops::Deref;

    enum Inner<T> {
        Owned(T),
        Shared(Arc<T>),

        Empty, // Only used for swapping from owned to shared.
    }

    pub struct MaybeOwned<T> {
        inner: Inner<T>,
    }

    impl<T> MaybeOwned<T> {
        pub fn new(val: T) -> MaybeOwned<T> { unreachable!() 



}

        #[inline]
        pub(crate) fn as_mut(&mut self) -> Option<&mut T> { unreachable!() 





}

        #[inline]
        pub fn assert_mut(&mut self) -> &mut T { unreachable!() 

}

        pub fn arc(&mut self) -> &Arc<T> { unreachable!() 





}

        #[inline]
        fn make_shared(&mut self) { unreachable!() 











}

        #[cold]
        #[inline(never)]
        fn unreachable() -> ! { unreachable!() 

}
    }

    impl<T: Default> Default for MaybeOwned<T> {
        fn default() -> MaybeOwned<T> { unreachable!() 

}
    }

    impl<T> Deref for MaybeOwned<T> {
        type Target = T;

        fn deref(&self) -> &T { unreachable!() 





}
    }
}
