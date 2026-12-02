/* Copyright 2019 Mozilla Foundation
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

// The basic validation algorithm here is copied from the "Validation
// Algorithm" section of the WebAssembly specification -
// https://webassembly.github.io/spec/core/appendix/algorithm.html.
//
// That algorithm is followed pretty closely here, namely `push_operand`,
// `pop_operand`, `push_ctrl`, and `pop_ctrl`. If anything here is a bit
// confusing it's recommended to read over that section to see how it maps to
// the various methods here.

#[cfg(feature = "simd")]
use crate::VisitSimdOperator;
use crate::{
    AbstractHeapType, BinaryReaderError, BlockType, BrTable, Catch, ContType, FieldType, FrameKind,
    FrameStack, FuncType, GlobalType, Handle, HeapType, Ieee32, Ieee64, MemArg, ModuleArity,
    RefType, Result, ResumeTable, StorageType, StructType, SubType, TableType, TryTable,
    UnpackedIndex, ValType, VisitOperator, WasmFeatures, WasmModuleResources,
    limits::MAX_WASM_FUNCTION_LOCALS,
};
use crate::{CompositeInnerType, Ordering, prelude::*};
use core::ops::{Deref, DerefMut};
use core::{cmp, iter, mem};

#[cfg(feature = "simd")]
mod simd;

pub(crate) struct OperatorValidator {
    pub(super) locals: Locals,
    local_inits: LocalInits,

    // This is a list of flags for wasm features which are used to gate various
    // instructions.
    pub(crate) features: WasmFeatures,

    // Temporary storage used during `match_stack_operands`
    popped_types_tmp: Vec<MaybeType>,

    /// The `control` list is the list of blocks that we're currently in.
    control: Vec<Frame>,
    /// The `operands` is the current type stack.
    operands: Vec<MaybeType>,

    /// Whether validation is happening in a shared context.
    shared: bool,

    /// A trace of all operand push/pop operations performed while validating an
    /// opcode. This is then compared to the arity that we report to double
    /// check that arity report's correctness. `true` is "push" and `false` is
    /// "pop".
    #[cfg(debug_assertions)]
    pub(crate) pop_push_log: Vec<bool>,
}

/// Captures the initialization of non-defaultable locals.
struct LocalInits {
    /// Records if a local is already initialized.
    local_inits: Vec<bool>,
    /// When `local_inits` is modified, the relevant `index` is recorded
    /// here to be undone when control pops.
    inits: Vec<u32>,
    /// The index of the first non-defaultable local.
    ///
    /// # Note
    ///
    /// This is an optimization so that we only have to perform expensive
    /// look-ups for locals that have a local index equal to or higher than this.
    first_non_default_local: u32,
}

impl Default for LocalInits {
    fn default() -> Self { unreachable!() 





}
}

impl LocalInits {
    /// Defines new function local parameters.
    pub fn define_params(&mut self, count: usize) { unreachable!() 




}

    /// Defines `count` function locals of type `ty`.
    pub fn define_locals(&mut self, count: u32, ty: ValType) { unreachable!() 












}

    /// Returns `true` if the local at `local_index` has already been initialized.
    #[inline]
    pub fn is_uninit(&self, local_index: u32) -> bool { unreachable!() 




}

    /// Marks the local at `local_index` as initialized.
    #[inline]
    pub fn set_init(&mut self, local_index: u32) { unreachable!() 




}

    /// Registers a new control frame and returns its `height`.
    pub fn push_ctrl(&mut self) -> usize { unreachable!() 

}

    /// Pops a control frame via its `height`.
    ///
    /// This uninitializes all locals that have been initialized within it.
    pub fn pop_ctrl(&mut self, height: usize) { unreachable!() 



}

    /// Clears the [`LocalInits`].
    ///
    /// After this operation `self` will be empty and ready for reuse.
    pub fn clear(&mut self) { unreachable!() 



}

    /// Returns `true` if `self` is empty.
    pub fn is_empty(&self) -> bool { unreachable!() 

}
}

// No science was performed in the creation of this number, feel free to change
// it if you so like.
const MAX_LOCALS_TO_TRACK: u32 = 50;

pub(super) struct Locals {
    // Total number of locals in the function.
    num_locals: u32,

    // The first MAX_LOCALS_TO_TRACK locals in a function. This is used to
    // optimize the theoretically common case where most functions don't have
    // many locals and don't need a full binary search in the entire local space
    // below.
    first: Vec<ValType>,

    // This is a "compressed" list of locals for this function. The list of
    // locals are represented as a list of tuples. The second element is the
    // type of the local, and the first element is monotonically increasing as
    // you visit elements of this list. The first element is the maximum index
    // of the local, after the previous index, of the type specified.
    //
    // This allows us to do a binary search on the list for a local's index for
    // `local.{get,set,tee}`. We do a binary search for the index desired, and
    // it either lies in a "hole" where the maximum index is specified later,
    // or it's at the end of the list meaning it's out of bounds.
    uncached: Vec<(u32, ValType)>,
}

/// A Wasm control flow block on the control flow stack during Wasm validation.
//
// # Dev. Note
//
// This structure corresponds to `ctrl_frame` as specified at in the validation
// appendix of the wasm spec
#[derive(Debug, Copy, Clone)]
pub struct Frame {
    /// Indicator for what kind of instruction pushed this frame.
    pub kind: FrameKind,
    /// The type signature of this frame, represented as a singular return type
    /// or a type index pointing into the module's types.
    pub block_type: BlockType,
    /// The index, below which, this frame cannot modify the operand stack.
    pub height: usize,
    /// Whether this frame is unreachable so far.
    pub unreachable: bool,
    /// The number of initializations in the stack at the time of its creation
    pub init_height: usize,
}

struct OperatorValidatorTemp<'validator, 'resources, T> {
    offset: usize,
    inner: &'validator mut OperatorValidator,
    resources: &'resources T,
}

#[derive(Default)]
pub struct OperatorValidatorAllocations {
    popped_types_tmp: Vec<MaybeType>,
    control: Vec<Frame>,
    operands: Vec<MaybeType>,
    local_inits: LocalInits,
    locals_first: Vec<ValType>,
    locals_uncached: Vec<(u32, ValType)>,
}

/// Type storage within the validator.
///
/// When managing the operand stack in unreachable code, the validator may not
/// fully know an operand's type. this unknown state is known as the `bottom`
/// type in the WebAssembly specification. Validating further instructions may
/// give us more information; either partial (`PartialRef`) or fully known.
#[derive(Debug, Copy, Clone)]
enum MaybeType<T = ValType> {
    /// The operand has no available type information due to unreachable code.
    ///
    /// This state represents "unknown" and corresponds to the `bottom` type in
    /// the WebAssembly specification. There are no constraints on what this
    /// type may be and it can match any other type during validation.
    Bottom,
    /// The operand is known to be a reference and we may know its abstract
    /// type.
    ///
    /// This state is not fully `Known`, however, because its type can be
    /// interpreted as either:
    /// - `shared` or not-`shared`
    /// -  nullable or not nullable
    ///
    /// No further refinements are required for WebAssembly instructions today
    /// but this may grow in the future.
    UnknownRef(Option<AbstractHeapType>),
    /// The operand is known to have type `T`.
    Known(T),
}

// The validator is pretty performance-sensitive and `MaybeType` is the main
// unit of storage, so assert that it doesn't exceed 4 bytes which is the
// current expected size.
#[test]
fn assert_maybe_type_small() {
    assert!(core::mem::size_of::<MaybeType>() == 4);
}

impl core::fmt::Display for MaybeType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 












}
}

impl From<ValType> for MaybeType {
    fn from(ty: ValType) -> MaybeType { unreachable!() 

}
}

impl From<RefType> for MaybeType {
    fn from(ty: RefType) -> MaybeType { unreachable!() 


}
}
impl From<MaybeType<RefType>> for MaybeType<ValType> {
    fn from(ty: MaybeType<RefType>) -> MaybeType<ValType> { unreachable!() 





}
}

impl MaybeType<RefType> {
    fn as_non_null(&self) -> MaybeType<RefType> { unreachable!() 





}

    fn is_maybe_shared(&self, resources: &impl WasmModuleResources) -> Option<bool> { unreachable!() 





}
}

impl OperatorValidator {
    fn new(features: &WasmFeatures, allocs: OperatorValidatorAllocations) -> Self { unreachable!() 






























}

    /// Creates a new operator validator which will be used to validate a
    /// function whose type is the `ty` index specified.
    ///
    /// The `resources` are used to learn about the function type underlying
    /// `ty`.
    pub fn new_func<T>(
        ty: u32,
        offset: usize,
        features: &WasmFeatures,
        resources: &T,
        allocs: OperatorValidatorAllocations,
    ) -> Result<Self>
    where
        T: WasmModuleResources,
    { unreachable!() 


































}

    /// Creates a new operator validator which will be used to validate an
    /// `init_expr` constant expression which should result in the `ty`
    /// specified.
    pub fn new_const_expr(
        features: &WasmFeatures,
        ty: ValType,
        allocs: OperatorValidatorAllocations,
    ) -> Self { unreachable!() 









}

    pub fn define_locals(
        &mut self,
        offset: usize,
        count: u32,
        mut ty: ValType,
        resources: &impl WasmModuleResources,
    ) -> Result<()> { unreachable!() 












}

    /// Returns the current operands stack height.
    pub fn operand_stack_height(&self) -> usize { unreachable!() 

}

    /// Returns the optional value type of the value operand at the given
    /// `depth` from the top of the operand stack.
    ///
    /// - Returns `None` if the `depth` is out of bounds.
    /// - Returns `Some(None)` if there is a value with unknown type
    /// at the given `depth`.
    ///
    /// # Note
    ///
    /// A `depth` of 0 will refer to the last operand on the stack.
    pub fn peek_operand_at(&self, depth: usize) -> Option<Option<ValType>> { unreachable!() 




}

    /// Returns the number of frames on the control flow stack.
    pub fn control_stack_height(&self) -> usize { unreachable!() 

}

    /// Validates a relative jump to the `depth` specified.
    ///
    /// Returns the type signature of the block that we're jumping to as well
    /// as the kind of block if the jump is valid. Otherwise returns an error.
    pub(crate) fn jump(&self, depth: u32) -> Option<(BlockType, FrameKind)> { unreachable!() 




}

    pub fn get_frame(&self, depth: usize) -> Option<&Frame> { unreachable!() 

}

    /// Create a temporary [`OperatorValidatorTemp`] for validation.
    pub fn with_resources<'a, 'validator, 'resources, T>(
        &'validator mut self,
        resources: &'resources T,
        offset: usize,
    ) -> impl VisitOperator<'a, Output = Result<()>> + ModuleArity + FrameStack + 'validator
    where
        T: WasmModuleResources,
        'resources: 'validator,
    {
        WasmProposalValidator(OperatorValidatorTemp {
            offset,
            inner: self,
            resources,
        })
    }

    /// Same as `with_resources` above but guarantees it's able to visit simd
    /// operators as well.
    #[cfg(feature = "simd")]
    pub fn with_resources_simd<'a, 'validator, 'resources, T>(
        &'validator mut self,
        resources: &'resources T,
        offset: usize,
    ) -> impl VisitSimdOperator<'a, Output = Result<()>> + ModuleArity + 'validator
    where
        T: WasmModuleResources,
        'resources: 'validator,
    {
        WasmProposalValidator(OperatorValidatorTemp {
            offset,
            inner: self,
            resources,
        })
    }

    pub fn into_allocations(mut self) -> OperatorValidatorAllocations { unreachable!() 















}

    fn record_pop(&mut self) { unreachable!() 




}

    fn record_push(&mut self) { unreachable!() 




}
}

impl<R> Deref for OperatorValidatorTemp<'_, '_, R> {
    type Target = OperatorValidator;
    fn deref(&self) -> &OperatorValidator { unreachable!() 

}
}

impl<R> DerefMut for OperatorValidatorTemp<'_, '_, R> {
    fn deref_mut(&mut self) -> &mut OperatorValidator { unreachable!() 

}
}

impl<'resources, R> OperatorValidatorTemp<'_, 'resources, R>
where
    R: WasmModuleResources,
{
    /// Pushes a type onto the operand stack.
    ///
    /// This is used by instructions to represent a value that is pushed to the
    /// operand stack. This can fail, but only if `Type` is feature gated.
    /// Otherwise the push operation always succeeds.
    fn push_operand<T>(&mut self, ty: T) -> Result<()>
    where
        T: Into<MaybeType>,
    { unreachable!() 





















}

    fn push_concrete_ref(&mut self, nullable: bool, type_index: u32) -> Result<()> { unreachable!() 











}

    fn pop_concrete_ref(&mut self, nullable: bool, type_index: u32) -> Result<MaybeType> { unreachable!() 











}

    /// Pop the given label types, checking that they are indeed present on the
    /// stack, and then push them back on again.
    fn pop_push_label_types(
        &mut self,
        label_types: impl PreciseIterator<Item = ValType>,
    ) -> Result<()> { unreachable!() 







}

    /// Attempts to pop a type from the operand stack.
    ///
    /// This function is used to remove types from the operand stack. The
    /// `expected` argument can be used to indicate that a type is required, or
    /// simply that something is needed to be popped.
    ///
    /// If `expected` is `Some(T)` then this will be guaranteed to return
    /// `T`, and it will only return success if the current block is
    /// unreachable or if `T` was found at the top of the operand stack.
    ///
    /// If `expected` is `None` then it indicates that something must be on the
    /// operand stack, but it doesn't matter what's on the operand stack. This
    /// is useful for polymorphic instructions like `select`.
    ///
    /// If `Some(T)` is returned then `T` was popped from the operand stack and
    /// matches `expected`. If `None` is returned then it means that `None` was
    /// expected and a type was successfully popped, but its exact type is
    /// indeterminate because the current block is unreachable.
    fn pop_operand(&mut self, expected: Option<ValType>) -> Result<MaybeType> { unreachable!() 



























}

    // This is the "real" implementation of `pop_operand` which is 100%
    // spec-compliant with little attention paid to efficiency since this is the
    // slow-path from the actual `pop_operand` function above.
    #[cold]
    fn _pop_operand(
        &mut self,
        expected: Option<ValType>,
        popped: Option<MaybeType>,
    ) -> Result<MaybeType> { unreachable!() 













































































}

    /// Match expected vs. actual operand.
    fn match_operand(
        &mut self,
        actual: ValType,
        expected: ValType,
    ) -> Result<(), BinaryReaderError> { unreachable!() 



}

    /// Match a type sequence to the top of the stack.
    fn match_stack_operands(
        &mut self,
        expected_tys: impl PreciseIterator<Item = ValType> + 'resources,
    ) -> Result<()> { unreachable!() 















}

    /// Pop a reference type from the operand stack.
    fn pop_ref(&mut self, expected: Option<RefType>) -> Result<MaybeType<RefType>> { unreachable!() 










}

    /// Pop a reference type from the operand stack, checking if it is a subtype
    /// of a nullable type of `expected` or the shared version of `expected`.
    ///
    /// This function returns the popped reference type and its `shared`-ness,
    /// saving extra lookups for concrete types.
    fn pop_maybe_shared_ref(&mut self, expected: AbstractHeapType) -> Result<MaybeType<RefType>> { unreachable!() 






































}

    /// Fetches the type for the local at `idx`, returning an error if it's out
    /// of bounds.
    fn local(&self, idx: u32) -> Result<ValType> { unreachable!() 








}

    /// Flags the current control frame as unreachable, additionally truncating
    /// the currently active operand stack.
    fn unreachable(&mut self) -> Result<()> { unreachable!() 





}

    /// Pushes a new frame onto the control stack.
    ///
    /// This operation is used when entering a new block such as an if, loop,
    /// or block itself. The `kind` of block is specified which indicates how
    /// breaks interact with this block's type. Additionally the type signature
    /// of the block is specified by `ty`.
    fn push_ctrl(&mut self, kind: FrameKind, ty: BlockType) -> Result<()> { unreachable!() 

















}

    /// Pops a frame from the control stack.
    ///
    /// This function is used when exiting a block and leaves a block scope.
    /// Internally this will validate that blocks have the correct result type.
    fn pop_ctrl(&mut self) -> Result<Frame> { unreachable!() 



























}

    /// Validates a relative jump to the `depth` specified.
    ///
    /// Returns the type signature of the block that we're jumping to as well
    /// as the kind of block if the jump is valid. Otherwise returns an error.
    fn jump(&self, depth: u32) -> Result<(BlockType, FrameKind)> { unreachable!() 




}

    /// Validates that `memory_index` is valid in this module, and returns the
    /// type of address used to index the memory specified.
    fn check_memory_index(&self, memory_index: u32) -> Result<ValType> { unreachable!() 




}

    /// Validates a `memarg for alignment and such (also the memory it
    /// references), and returns the type of index used to address the memory.
    fn check_memarg(&self, memarg: MemArg) -> Result<ValType> { unreachable!() 











}

    fn check_floats_enabled(&self) -> Result<()> { unreachable!() 




}

    fn check_shared_memarg(&self, memarg: MemArg) -> Result<ValType> { unreachable!() 







}

    /// Validates a block type, primarily with various in-flight proposals.
    fn check_block_type(&self, ty: &mut BlockType) -> Result<()> { unreachable!() 

















}

    /// Returns the corresponding function type for the `func` item located at
    /// `function_index`.
    fn type_of_function(&self, function_index: u32) -> Result<&'resources FuncType> { unreachable!() 








}

    /// Checks a call-style instruction which will be invoking the function `ty`
    /// specified.
    ///
    /// This will pop parameters from the operand stack for the function's
    /// parameters and then push the results of the function on the stack.
    fn check_call_ty(&mut self, ty: &FuncType) -> Result<()> { unreachable!() 









}

    /// Similar to `check_call_ty` except used for tail-call instructions.
    fn check_return_call_ty(&mut self, ty: &FuncType) -> Result<()> { unreachable!() 














}

    /// Checks the immediate `type_index` of a `call_ref`-style instruction
    /// (also `return_call_ref`).
    ///
    /// This will validate that the value on the stack is a `(ref type_index)`
    /// or a subtype. This will then return the corresponding function type used
    /// for this call (to be used with `check_call_ty` or
    /// `check_return_call_ty`).
    fn check_call_ref_ty(&mut self, type_index: u32) -> Result<&'resources FuncType> { unreachable!() 






}

    /// Validates the immediate operands of a `call_indirect` or
    /// `return_call_indirect` instruction.
    ///
    /// This will validate that `table_index` is valid and a funcref table. It
    /// will additionally pop the index argument which is used to index into the
    /// table.
    ///
    /// The return value of this function is the function type behind
    /// `type_index` which must then be passed to `check_{call,return_call}_ty`.
    fn check_call_indirect_ty(
        &mut self,
        type_index: u32,
        table_index: u32,
    ) -> Result<&'resources FuncType> { unreachable!() 












}

    /// Validates a `return` instruction, popping types from the operand
    /// stack that the function needs.
    fn check_return(&mut self) -> Result<()> { unreachable!() 






}

    /// Check that the given type has the same result types as the current
    /// function's results.
    fn check_func_type_same_results(&self, callee_ty: &FuncType) -> Result<()> { unreachable!() 

























}

    /// Checks the validity of a common comparison operator.
    fn check_cmp_op(&mut self, ty: ValType) -> Result<()> { unreachable!() 




}

    /// Checks the validity of a common float comparison operator.
    fn check_fcmp_op(&mut self, ty: ValType) -> Result<()> { unreachable!() 



}

    /// Checks the validity of a common unary operator.
    fn check_unary_op(&mut self, ty: ValType) -> Result<()> { unreachable!() 



}

    /// Checks the validity of a common unary float operator.
    fn check_funary_op(&mut self, ty: ValType) -> Result<()> { unreachable!() 



}

    /// Checks the validity of a common conversion operator.
    fn check_conversion_op(&mut self, into: ValType, from: ValType) -> Result<()> { unreachable!() 



}

    /// Checks the validity of a common float conversion operator.
    fn check_fconversion_op(&mut self, into: ValType, from: ValType) -> Result<()> { unreachable!() 



}

    /// Checks the validity of a common binary operator.
    fn check_binary_op(&mut self, ty: ValType) -> Result<()> { unreachable!() 




}

    /// Checks the validity of a common binary float operator.
    fn check_fbinary_op(&mut self, ty: ValType) -> Result<()> { unreachable!() 



}

    /// Checks the validity of an atomic load operator.
    fn check_atomic_load(&mut self, memarg: MemArg, load_ty: ValType) -> Result<()> { unreachable!() 




}

    /// Checks the validity of an atomic store operator.
    fn check_atomic_store(&mut self, memarg: MemArg, store_ty: ValType) -> Result<()> { unreachable!() 




}

    /// Checks the validity of atomic binary operator on memory.
    fn check_atomic_binary_memory_op(&mut self, memarg: MemArg, op_ty: ValType) -> Result<()> { unreachable!() 





}

    /// Checks the validity of an atomic compare exchange operator on memories.
    fn check_atomic_binary_memory_cmpxchg(&mut self, memarg: MemArg, op_ty: ValType) -> Result<()> { unreachable!() 






}

    /// Common helper for `ref.test` and `ref.cast` downcasting/checking
    /// instructions. Returns the given `heap_type` as a `ValType`.
    fn check_downcast(&mut self, nullable: bool, mut heap_type: HeapType) -> Result<RefType> { unreachable!() 











}

    /// Common helper for both nullable and non-nullable variants of `ref.test`
    /// instructions.
    fn check_ref_test(&mut self, nullable: bool, heap_type: HeapType) -> Result<()> { unreachable!() 


}

    /// Common helper for both nullable and non-nullable variants of `ref.cast`
    /// instructions.
    fn check_ref_cast(&mut self, nullable: bool, heap_type: HeapType) -> Result<()> { unreachable!() 


}

    /// Common helper for checking the types of globals accessed with atomic RMW
    /// instructions, which only allow `i32` and `i64`.
    fn check_atomic_global_rmw_ty(&self, global_index: u32) -> Result<ValType> { unreachable!() 








}

    /// Common helper for checking the types of structs accessed with atomic RMW
    /// instructions, which only allow `i32` and `i64` types.
    fn check_struct_atomic_rmw(
        &mut self,
        op: &'static str,
        struct_type_index: u32,
        field_index: u32,
    ) -> Result<()> { unreachable!() 














}

    /// Common helper for checking the types of arrays accessed with atomic RMW
    /// instructions, which only allow `i32` and `i64`.
    fn check_array_atomic_rmw(&mut self, op: &'static str, type_index: u32) -> Result<()> { unreachable!() 















}

    fn element_type_at(&self, elem_index: u32) -> Result<RefType> { unreachable!() 








}

    fn sub_type_at(&self, at: u32) -> Result<&'resources SubType> { unreachable!() 



}

    fn struct_type_at(&self, at: u32) -> Result<&'resources StructType> { unreachable!() 















}

    fn struct_field_at(&self, struct_type_index: u32, field_index: u32) -> Result<FieldType> { unreachable!() 










}

    fn mutable_struct_field_at(
        &self,
        struct_type_index: u32,
        field_index: u32,
    ) -> Result<FieldType> { unreachable!() 








}

    fn array_type_at(&self, at: u32) -> Result<FieldType> { unreachable!() 















}

    fn mutable_array_type_at(&self, at: u32) -> Result<FieldType> { unreachable!() 








}

    fn func_type_at(&self, at: u32) -> Result<&'resources FuncType> { unreachable!() 















}

    fn cont_type_at(&self, at: u32) -> Result<&ContType> { unreachable!() 












}

    fn func_type_of_cont_type(&self, cont_ty: &ContType) -> &'resources FuncType { unreachable!() 


}

    fn tag_at(&self, at: u32) -> Result<&'resources FuncType> { unreachable!() 



}

    // Similar to `tag_at`, but checks that the result type is
    // empty. This is necessary when enabling the stack switching
    // feature as it allows non-empty result types on tags.
    fn exception_tag_at(&self, at: u32) -> Result<&'resources FuncType> { unreachable!() 








}

    fn global_type_at(&self, at: u32) -> Result<GlobalType> { unreachable!() 











}

    /// Validates that the `table` is valid and returns the type it points to.
    fn table_type_at(&self, table: u32) -> Result<TableType> { unreachable!() 















}

    fn params(&self, ty: BlockType) -> Result<impl PreciseIterator<Item = ValType> + 'resources> {
        Ok(match ty {
            BlockType::Empty | BlockType::Type(_) => Either::B(None.into_iter()),
            BlockType::FuncType(t) => Either::A(self.func_type_at(t)?.params().iter().copied()),
        })
    }

    fn results(&self, ty: BlockType) -> Result<impl PreciseIterator<Item = ValType> + 'resources> {
        Ok(match ty {
            BlockType::Empty => Either::B(None.into_iter()),
            BlockType::Type(t) => Either::B(Some(t).into_iter()),
            BlockType::FuncType(t) => Either::A(self.func_type_at(t)?.results().iter().copied()),
        })
    }

    fn label_types(
        &self,
        ty: BlockType,
        kind: FrameKind,
    ) -> Result<impl PreciseIterator<Item = ValType> + 'resources> {
        Ok(match kind {
            FrameKind::Loop => Either::A(self.params(ty)?),
            _ => Either::B(self.results(ty)?),
        })
    }

    fn check_data_segment(&self, data_index: u32) -> Result<()> { unreachable!() 





}

    fn check_resume_table(
        &mut self,
        table: ResumeTable,
        type_index: u32, // The type index annotation on the `resume` instruction, which `table` appears on.
    ) -> Result<&'resources FuncType> { unreachable!() 












































































}

    /// Applies `is_subtype` pointwise two equally sized collections
    /// (i.e. equally sized after skipped elements).
    fn is_subtype_many(&mut self, ts1: &[ValType], ts2: &[ValType]) -> bool { unreachable!() 




}

    fn check_binop128(&mut self) -> Result<()> { unreachable!() 







}

    fn check_i64_mul_wide(&mut self) -> Result<()> { unreachable!() 





}

    fn check_enabled(&self, flag: bool, desc: &str) -> Result<()> { unreachable!() 




}
}

pub fn ty_to_str(ty: ValType) -> &'static str { unreachable!() 








}

/// A wrapper "visitor" around the real operator validator internally which
/// exists to check that the required wasm feature is enabled to proceed with
/// validation.
///
/// This validator is macro-generated to ensure that the proposal listed in this
/// crate's macro matches the one that's validated here. Each instruction's
/// visit method validates the specified proposal is enabled and then delegates
/// to `OperatorValidatorTemp` to perform the actual opcode validation.
struct WasmProposalValidator<'validator, 'resources, T>(
    OperatorValidatorTemp<'validator, 'resources, T>,
);

#[cfg_attr(not(feature = "simd"), allow(unused_macro_rules))]
macro_rules! validate_proposal {
    ($( @$proposal:ident $op:ident $({ $($arg:ident: $argty:ty),* })? => $visit:ident ($($ann:tt)*))*) => {
        $(
            fn $visit(&mut self $($(,$arg: $argty)*)?) -> Result<()> {
                validate_proposal!(validate self $proposal / $op);
                self.0.$visit($( $($arg),* )?)
            }
        )*
    };

    (validate self mvp / $op:ident) => {};

    // These opcodes are handled specially below as they were introduced in the
    // bulk memory proposal but are gated by the `bulk_memory_opt`
    // "sub-proposal".
    (validate self $proposal:ident / MemoryFill) => {};
    (validate self $proposal:ident / MemoryCopy) => {};

    (validate $self:ident $proposal:ident / $op:ident) => {
        $self.0.check_enabled($self.0.features.$proposal(), validate_proposal!(desc $proposal))?
    };

    (desc simd) => ("SIMD");
    (desc relaxed_simd) => ("relaxed SIMD");
    (desc threads) => ("threads");
    (desc shared_everything_threads) => ("shared-everything-threads");
    (desc saturating_float_to_int) => ("saturating float to int conversions");
    (desc reference_types) => ("reference types");
    (desc bulk_memory) => ("bulk memory");
    (desc sign_extension) => ("sign extension operations");
    (desc exceptions) => ("exceptions");
    (desc tail_call) => ("tail calls");
    (desc function_references) => ("function references");
    (desc memory_control) => ("memory control");
    (desc gc) => ("gc");
    (desc legacy_exceptions) => ("legacy exceptions");
    (desc stack_switching) => ("stack switching");
    (desc wide_arithmetic) => ("wide arithmetic");
}

impl<'a, T> VisitOperator<'a> for WasmProposalValidator<'_, '_, T>
where
    T: WasmModuleResources,
{
    type Output = Result<()>;

    #[cfg(feature = "simd")]
    fn simd_visitor(&mut self) -> Option<&mut dyn VisitSimdOperator<'a, Output = Self::Output>> { unreachable!() 

}

    crate::for_each_visit_operator!(validate_proposal);
}

#[cfg(feature = "simd")]
impl<'a, T> VisitSimdOperator<'a> for WasmProposalValidator<'_, '_, T>
where
    T: WasmModuleResources,
{
    crate::for_each_visit_simd_operator!(validate_proposal);
}

#[track_caller]
#[inline]
fn debug_assert_type_indices_are_ids(ty: ValType) { unreachable!() 










}

impl<'a, T> VisitOperator<'a> for OperatorValidatorTemp<'_, '_, T>
where
    T: WasmModuleResources,
{
    type Output = Result<()>;

    #[cfg(feature = "simd")]
    fn simd_visitor(&mut self) -> Option<&mut dyn VisitSimdOperator<'a, Output = Self::Output>> { unreachable!() 

}

    fn visit_nop(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_unreachable(&mut self) -> Self::Output { unreachable!() 


}
    fn visit_block(&mut self, mut ty: BlockType) -> Self::Output { unreachable!() 






}
    fn visit_loop(&mut self, mut ty: BlockType) -> Self::Output { unreachable!() 






}
    fn visit_if(&mut self, mut ty: BlockType) -> Self::Output { unreachable!() 







}
    fn visit_else(&mut self) -> Self::Output { unreachable!() 






}
    fn visit_try_table(&mut self, mut ty: TryTable) -> Self::Output { unreachable!() 












































































}
    fn visit_throw(&mut self, index: u32) -> Self::Output { unreachable!() 









}
    fn visit_throw_ref(&mut self) -> Self::Output { unreachable!() 



}
    fn visit_end(&mut self) -> Self::Output { unreachable!() 

















}
    fn visit_br(&mut self, relative_depth: u32) -> Self::Output { unreachable!() 






}
    fn visit_br_if(&mut self, relative_depth: u32) -> Self::Output { unreachable!() 





}
    fn visit_br_table(&mut self, table: BrTable) -> Self::Output { unreachable!() 




















}
    fn visit_return(&mut self) -> Self::Output { unreachable!() 


}
    fn visit_call(&mut self, function_index: u32) -> Self::Output { unreachable!() 



}
    fn visit_return_call(&mut self, function_index: u32) -> Self::Output { unreachable!() 



}
    fn visit_call_ref(&mut self, type_index: u32) -> Self::Output { unreachable!() 



}
    fn visit_return_call_ref(&mut self, type_index: u32) -> Self::Output { unreachable!() 



}
    fn visit_call_indirect(&mut self, type_index: u32, table_index: u32) -> Self::Output { unreachable!() 



}
    fn visit_return_call_indirect(&mut self, type_index: u32, table_index: u32) -> Self::Output { unreachable!() 



}
    fn visit_drop(&mut self) -> Self::Output { unreachable!() 


}
    fn visit_select(&mut self) -> Self::Output { unreachable!() 



































}
    fn visit_typed_select(&mut self, mut ty: ValType) -> Self::Output { unreachable!() 







}
    fn visit_typed_select_multi(&mut self, tys: Vec<ValType>) -> Self::Output { unreachable!() 


}
    fn visit_local_get(&mut self, local_index: u32) -> Self::Output { unreachable!() 







}
    fn visit_local_set(&mut self, local_index: u32) -> Self::Output { unreachable!() 




}
    fn visit_local_tee(&mut self, local_index: u32) -> Self::Output { unreachable!() 





}
    fn visit_global_get(&mut self, global_index: u32) -> Self::Output { unreachable!() 




}
    fn visit_global_atomic_get(&mut self, _ordering: Ordering, global_index: u32) -> Self::Output { unreachable!() 













}
    fn visit_global_set(&mut self, global_index: u32) -> Self::Output { unreachable!() 









}
    fn visit_global_atomic_set(&mut self, _ordering: Ordering, global_index: u32) -> Self::Output { unreachable!() 












}
    fn visit_global_atomic_rmw_add(
        &mut self,
        _ordering: crate::Ordering,
        global_index: u32,
    ) -> Self::Output { unreachable!() 


}
    fn visit_global_atomic_rmw_sub(
        &mut self,
        _ordering: crate::Ordering,
        global_index: u32,
    ) -> Self::Output { unreachable!() 


}
    fn visit_global_atomic_rmw_and(
        &mut self,
        _ordering: crate::Ordering,
        global_index: u32,
    ) -> Self::Output { unreachable!() 


}
    fn visit_global_atomic_rmw_or(
        &mut self,
        _ordering: crate::Ordering,
        global_index: u32,
    ) -> Self::Output { unreachable!() 


}
    fn visit_global_atomic_rmw_xor(
        &mut self,
        _ordering: crate::Ordering,
        global_index: u32,
    ) -> Self::Output { unreachable!() 


}
    fn visit_global_atomic_rmw_xchg(
        &mut self,
        _ordering: crate::Ordering,
        global_index: u32,
    ) -> Self::Output { unreachable!() 











}
    fn visit_global_atomic_rmw_cmpxchg(
        &mut self,
        _ordering: crate::Ordering,
        global_index: u32,
    ) -> Self::Output { unreachable!() 











}

    fn visit_i32_load(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i64_load(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_f32_load(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 





}
    fn visit_f64_load(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 





}
    fn visit_i32_load8_s(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i32_load8_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_load16_s(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i32_load16_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_load8_s(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i64_load8_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_load16_s(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i64_load16_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_load32_s(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i64_load32_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_store(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i64_store(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_f32_store(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 





}
    fn visit_f64_store(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 





}
    fn visit_i32_store8(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i32_store16(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i64_store8(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i64_store16(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_i64_store32(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 




}
    fn visit_memory_size(&mut self, mem: u32) -> Self::Output { unreachable!() 



}
    fn visit_memory_grow(&mut self, mem: u32) -> Self::Output { unreachable!() 




}
    fn visit_i32_const(&mut self, _value: i32) -> Self::Output { unreachable!() 


}
    fn visit_i64_const(&mut self, _value: i64) -> Self::Output { unreachable!() 


}
    fn visit_f32_const(&mut self, _value: Ieee32) -> Self::Output { unreachable!() 



}
    fn visit_f64_const(&mut self, _value: Ieee64) -> Self::Output { unreachable!() 



}
    fn visit_i32_eqz(&mut self) -> Self::Output { unreachable!() 



}
    fn visit_i32_eq(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_ne(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_lt_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_lt_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_gt_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_gt_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_le_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_le_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_ge_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_ge_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_eqz(&mut self) -> Self::Output { unreachable!() 



}
    fn visit_i64_eq(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_ne(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_lt_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_lt_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_gt_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_gt_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_le_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_le_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_ge_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_ge_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_eq(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_ne(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_lt(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_gt(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_le(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_ge(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_eq(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_ne(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_lt(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_gt(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_le(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_ge(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_clz(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_ctz(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_popcnt(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_add(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_sub(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_mul(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_div_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_div_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_rem_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_rem_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_and(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_or(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_xor(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_shl(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_shr_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_shr_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_rotl(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_rotr(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_clz(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_ctz(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_popcnt(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_add(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_sub(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_mul(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_div_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_div_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_rem_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_rem_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_and(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_or(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_xor(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_shl(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_shr_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_shr_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_rotl(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_rotr(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_abs(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_neg(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_ceil(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_floor(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_trunc(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_nearest(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_sqrt(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_add(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_sub(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_mul(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_div(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_min(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_max(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_copysign(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_abs(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_neg(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_ceil(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_floor(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_trunc(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_nearest(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_sqrt(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_add(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_sub(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_mul(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_div(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_min(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_max(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_copysign(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_wrap_i64(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_trunc_f32_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_trunc_f32_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_trunc_f64_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_trunc_f64_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_extend_i32_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_extend_i32_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_trunc_f32_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_trunc_f32_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_trunc_f64_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_trunc_f64_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_convert_i32_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_convert_i32_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_convert_i64_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_convert_i64_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_demote_f64(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_convert_i32_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_convert_i32_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_convert_i64_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_convert_i64_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_promote_f32(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_reinterpret_f32(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_reinterpret_f64(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f32_reinterpret_i32(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_f64_reinterpret_i64(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_trunc_sat_f32_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_trunc_sat_f32_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_trunc_sat_f64_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_trunc_sat_f64_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_trunc_sat_f32_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_trunc_sat_f32_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_trunc_sat_f64_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_trunc_sat_f64_u(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_extend8_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_extend16_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_extend8_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_extend16_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i64_extend32_s(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_load(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_load16_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_load8_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_load(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_load32_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_load16_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_load8_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_store(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_store16(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_store8(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_store(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_store32(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_store16(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_store8(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw_add(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw_sub(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw_and(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw_or(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw_xor(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw16_add_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw16_sub_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw16_and_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw16_or_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw16_xor_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw8_add_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw8_sub_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw8_and_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw8_or_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw8_xor_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw_add(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw_sub(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw_and(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw_or(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw_xor(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw32_add_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw32_sub_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw32_and_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw32_or_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw32_xor_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw16_add_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw16_sub_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw16_and_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw16_or_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw16_xor_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw8_add_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw8_sub_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw8_and_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw8_or_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw8_xor_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw_xchg(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw16_xchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw8_xchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw_cmpxchg(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw16_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i32_atomic_rmw8_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw_xchg(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw32_xchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw16_xchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw8_xchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw_cmpxchg(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw32_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw16_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_i64_atomic_rmw8_cmpxchg_u(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_memory_atomic_notify(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 

}
    fn visit_memory_atomic_wait32(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 






}
    fn visit_memory_atomic_wait64(&mut self, memarg: MemArg) -> Self::Output { unreachable!() 






}
    fn visit_atomic_fence(&mut self) -> Self::Output { unreachable!() 

}
    fn visit_ref_null(&mut self, mut heap_type: HeapType) -> Self::Output { unreachable!() 












}

    fn visit_ref_as_non_null(&mut self) -> Self::Output { unreachable!() 



}
    fn visit_br_on_null(&mut self, relative_depth: u32) -> Self::Output { unreachable!() 






}
    fn visit_br_on_non_null(&mut self, relative_depth: u32) -> Self::Output { unreachable!() 


















}
    fn visit_ref_is_null(&mut self) -> Self::Output { unreachable!() 



}
    fn visit_ref_func(&mut self, function_index: u32) -> Self::Output { unreachable!() 




















}
    fn visit_ref_eq(&mut self) -> Self::Output { unreachable!() 



















}
    fn visit_memory_init(&mut self, segment: u32, mem: u32) -> Self::Output { unreachable!() 






}
    fn visit_data_drop(&mut self, segment: u32) -> Self::Output { unreachable!() 


}
    fn visit_memory_copy(&mut self, dst: u32, src: u32) -> Self::Output { unreachable!() 
















}
    fn visit_memory_fill(&mut self, mem: u32) -> Self::Output { unreachable!() 






}
    fn visit_memory_discard(&mut self, mem: u32) -> Self::Output { unreachable!() 




}
    fn visit_table_init(&mut self, segment: u32, table: u32) -> Self::Output { unreachable!() 












}
    fn visit_elem_drop(&mut self, segment: u32) -> Self::Output { unreachable!() 


}
    fn visit_table_copy(&mut self, dst_table: u32, src_table: u32) -> Self::Output { unreachable!() 





















}
    fn visit_table_get(&mut self, table: u32) -> Self::Output { unreachable!() 





}
    fn visit_table_atomic_get(&mut self, _ordering: Ordering, table: u32) -> Self::Output { unreachable!() 













}
    fn visit_table_set(&mut self, table: u32) -> Self::Output { unreachable!() 





}
    fn visit_table_atomic_set(&mut self, _ordering: Ordering, table: u32) -> Self::Output { unreachable!() 













}
    fn visit_table_grow(&mut self, table: u32) -> Self::Output { unreachable!() 






}
    fn visit_table_size(&mut self, table: u32) -> Self::Output { unreachable!() 



}
    fn visit_table_fill(&mut self, table: u32) -> Self::Output { unreachable!() 






}
    fn visit_table_atomic_rmw_xchg(&mut self, _ordering: Ordering, table: u32) -> Self::Output { unreachable!() 














}
    fn visit_table_atomic_rmw_cmpxchg(&mut self, _ordering: Ordering, table: u32) -> Self::Output { unreachable!() 















}
    fn visit_struct_new(&mut self, struct_type_index: u32) -> Self::Output { unreachable!() 






}
    fn visit_struct_new_default(&mut self, type_index: u32) -> Self::Output { unreachable!() 












}
    fn visit_struct_get(&mut self, struct_type_index: u32, field_index: u32) -> Self::Output { unreachable!() 









}
    fn visit_struct_atomic_get(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 



















}
    fn visit_struct_get_s(&mut self, struct_type_index: u32, field_index: u32) -> Self::Output { unreachable!() 









}
    fn visit_struct_atomic_get_s(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 








}
    fn visit_struct_get_u(&mut self, struct_type_index: u32, field_index: u32) -> Self::Output { unreachable!() 









}
    fn visit_struct_atomic_get_u(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 








}
    fn visit_struct_set(&mut self, struct_type_index: u32, field_index: u32) -> Self::Output { unreachable!() 




}
    fn visit_struct_atomic_set(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 



















}
    fn visit_struct_atomic_rmw_add(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 

}
    fn visit_struct_atomic_rmw_sub(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 

}
    fn visit_struct_atomic_rmw_and(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 

}
    fn visit_struct_atomic_rmw_or(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 

}
    fn visit_struct_atomic_rmw_xor(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 

}
    fn visit_struct_atomic_rmw_xchg(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 



















}
    fn visit_struct_atomic_rmw_cmpxchg(
        &mut self,
        _ordering: Ordering,
        struct_type_index: u32,
        field_index: u32,
    ) -> Self::Output { unreachable!() 




















}
    fn visit_array_new(&mut self, type_index: u32) -> Self::Output { unreachable!() 




}
    fn visit_array_new_default(&mut self, type_index: u32) -> Self::Output { unreachable!() 










}
    fn visit_array_new_fixed(&mut self, type_index: u32, n: u32) -> Self::Output { unreachable!() 






}
    fn visit_array_new_data(&mut self, type_index: u32, data_index: u32) -> Self::Output { unreachable!() 













}
    fn visit_array_new_elem(&mut self, type_index: u32, elem_index: u32) -> Self::Output { unreachable!() 






















}
    fn visit_array_get(&mut self, type_index: u32) -> Self::Output { unreachable!() 











}
    fn visit_array_atomic_get(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 

















}
    fn visit_array_get_s(&mut self, type_index: u32) -> Self::Output { unreachable!() 











}
    fn visit_array_atomic_get_s(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 







}
    fn visit_array_get_u(&mut self, type_index: u32) -> Self::Output { unreachable!() 











}
    fn visit_array_atomic_get_u(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 







}
    fn visit_array_set(&mut self, type_index: u32) -> Self::Output { unreachable!() 





}
    fn visit_array_atomic_set(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 

















}
    fn visit_array_len(&mut self) -> Self::Output { unreachable!() 


}
    fn visit_array_fill(&mut self, array_type_index: u32) -> Self::Output { unreachable!() 






}
    fn visit_array_copy(&mut self, type_index_dst: u32, type_index_src: u32) -> Self::Output { unreachable!() 


































}
    fn visit_array_init_data(
        &mut self,
        array_type_index: u32,
        array_data_index: u32,
    ) -> Self::Output { unreachable!() 















}
    fn visit_array_init_elem(&mut self, type_index: u32, elem_index: u32) -> Self::Output { unreachable!() 
























}
    fn visit_array_atomic_rmw_add(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 

}
    fn visit_array_atomic_rmw_sub(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 

}
    fn visit_array_atomic_rmw_and(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 

}
    fn visit_array_atomic_rmw_or(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 

}
    fn visit_array_atomic_rmw_xor(&mut self, _ordering: Ordering, type_index: u32) -> Self::Output { unreachable!() 

}
    fn visit_array_atomic_rmw_xchg(
        &mut self,
        _ordering: Ordering,
        type_index: u32,
    ) -> Self::Output { unreachable!() 




















}
    fn visit_array_atomic_rmw_cmpxchg(
        &mut self,
        _ordering: Ordering,
        type_index: u32,
    ) -> Self::Output { unreachable!() 





















}
    fn visit_any_convert_extern(&mut self) -> Self::Output { unreachable!() 















}
    fn visit_extern_convert_any(&mut self) -> Self::Output { unreachable!() 















}
    fn visit_ref_test_non_null(&mut self, heap_type: HeapType) -> Self::Output { unreachable!() 

}
    fn visit_ref_test_nullable(&mut self, heap_type: HeapType) -> Self::Output { unreachable!() 

}
    fn visit_ref_cast_non_null(&mut self, heap_type: HeapType) -> Self::Output { unreachable!() 

}
    fn visit_ref_cast_nullable(&mut self, heap_type: HeapType) -> Self::Output { unreachable!() 

}
    fn visit_br_on_cast(
        &mut self,
        relative_depth: u32,
        mut from_ref_type: RefType,
        mut to_ref_type: RefType,
    ) -> Self::Output { unreachable!() 





































}
    fn visit_br_on_cast_fail(
        &mut self,
        relative_depth: u32,
        mut from_ref_type: RefType,
        mut to_ref_type: RefType,
    ) -> Self::Output { unreachable!() 




































}
    fn visit_ref_i31(&mut self) -> Self::Output { unreachable!() 


}
    fn visit_ref_i31_shared(&mut self) -> Self::Output { unreachable!() 




}
    fn visit_i31_get_s(&mut self) -> Self::Output { unreachable!() 


}
    fn visit_i31_get_u(&mut self) -> Self::Output { unreachable!() 


}
    fn visit_try(&mut self, mut ty: BlockType) -> Self::Output { unreachable!() 






}
    fn visit_catch(&mut self, index: u32) -> Self::Output { unreachable!() 




















}
    fn visit_rethrow(&mut self, relative_depth: u32) -> Self::Output { unreachable!() 











}
    fn visit_delegate(&mut self, relative_depth: u32) -> Self::Output { unreachable!() 











}
    fn visit_catch_all(&mut self) -> Self::Output { unreachable!() 
















}
    fn visit_cont_new(&mut self, type_index: u32) -> Self::Output { unreachable!() 





}
    fn visit_cont_bind(&mut self, argument_index: u32, result_index: u32) -> Self::Output { unreachable!() 



































}
    fn visit_suspend(&mut self, tag_index: u32) -> Self::Output { unreachable!() 








}
    fn visit_resume(&mut self, type_index: u32, table: ResumeTable) -> Self::Output { unreachable!() 













}
    fn visit_resume_throw(
        &mut self,
        type_index: u32,
        tag_index: u32,
        table: ResumeTable,
    ) -> Self::Output { unreachable!() 


















}
    fn visit_switch(&mut self, type_index: u32, tag_index: u32) -> Self::Output { unreachable!() 


























































}
    fn visit_i64_add128(&mut self) -> Result<()> { unreachable!() 

}
    fn visit_i64_sub128(&mut self) -> Result<()> { unreachable!() 

}
    fn visit_i64_mul_wide_s(&mut self) -> Result<()> { unreachable!() 

}
    fn visit_i64_mul_wide_u(&mut self) -> Result<()> { unreachable!() 

}
}

#[derive(Clone, Debug)]
enum Either<A, B> {
    A(A),
    B(B),
}

impl<A, B> Iterator for Either<A, B>
where
    A: Iterator,
    B: Iterator<Item = A::Item>,
{
    type Item = A::Item;
    fn next(&mut self) -> Option<A::Item> { unreachable!() 




}
}

impl<A, B> DoubleEndedIterator for Either<A, B>
where
    A: DoubleEndedIterator,
    B: DoubleEndedIterator<Item = A::Item>,
{
    fn next_back(&mut self) -> Option<A::Item> { unreachable!() 




}
}

impl<A, B> ExactSizeIterator for Either<A, B>
where
    A: ExactSizeIterator,
    B: ExactSizeIterator<Item = A::Item>,
{
    fn len(&self) -> usize { unreachable!() 




}
}

trait PreciseIterator: ExactSizeIterator + DoubleEndedIterator + Clone + core::fmt::Debug {}
impl<T: ExactSizeIterator + DoubleEndedIterator + Clone + core::fmt::Debug> PreciseIterator for T {}

impl Locals {
    /// Defines another group of `count` local variables of type `ty`.
    ///
    /// Returns `true` if the definition was successful. Local variable
    /// definition is unsuccessful in case the amount of total variables
    /// after definition exceeds the allowed maximum number.
    fn define(&mut self, count: u32, ty: ValType) -> bool { unreachable!() 


















}

    /// Returns the number of defined local variables.
    pub(super) fn len_locals(&self) -> u32 { unreachable!() 

}

    /// Returns the type of the local variable at the given index if any.
    #[inline]
    pub(super) fn get(&self, idx: u32) -> Option<ValType> { unreachable!() 




}

    fn get_bsearch(&self, idx: u32) -> Option<ValType> { unreachable!() 












}
}

impl<R> ModuleArity for WasmProposalValidator<'_, '_, R>
where
    R: WasmModuleResources,
{
    fn tag_type_arity(&self, at: u32) -> Option<(u32, u32)> { unreachable!() 




}

    fn type_index_of_function(&self, function_idx: u32) -> Option<u32> { unreachable!() 

}

    fn sub_type_at(&self, type_idx: u32) -> Option<&SubType> { unreachable!() 

}

    fn func_type_of_cont_type(&self, c: &ContType) -> Option<&FuncType> { unreachable!() 

}

    fn sub_type_of_ref_type(&self, rt: &RefType) -> Option<&SubType> { unreachable!() 


}

    fn control_stack_height(&self) -> u32 { unreachable!() 

}

    fn label_block(&self, depth: u32) -> Option<(BlockType, FrameKind)> { unreachable!() 

}
}

impl<R> FrameStack for WasmProposalValidator<'_, '_, R>
where
    R: WasmModuleResources,
{
    fn current_frame(&self) -> Option<FrameKind> { unreachable!() 

}
}
