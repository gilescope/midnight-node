// This file is part of MIDNIGHT-ZK.
// Copyright (C) 2025 Midnight Foundation
// SPDX-License-Identifier: Apache-2.0
// Licensed under the Apache License, Version 2.0 (the "License");
// You may not use this file except in compliance with the License.
// You may obtain a copy of the License at
// http://www.apache.org/licenses/LICENSE-2.0
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! A gadget that implement all basic basic operations in the native field, i.e.
//! basic field operations, decompositions and comparisons

use std::{cell::RefCell, cmp::min, collections::HashMap, marker::PhantomData, rc::Rc};

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::Error,
};
use num_bigint::BigUint;
use num_traits::Zero;
#[cfg(any(test, feature = "testing"))]
use {
    crate::field::decomposition::chip::P2RDecompositionConfig,
    crate::field::decomposition::pow2range::Pow2RangeChip,
    crate::field::native::{NB_ARITH_COLS, NB_ARITH_FIXED_COLS},
    crate::testing_utils::FromScratch,
    crate::testing_utils::Sampleable,
    crate::utils::ComposableChip,
    midnight_proofs::plonk::{Column, ConstraintSystem, Instance},
    rand::Rng,
    rand::RngCore,
};

use crate::{
    field::{
        decomposition::{chip::P2RDecompositionChip, instructions::CoreDecompositionInstructions},
        NativeChip,
    },
    instructions::{
        public_input::CommittedInstanceInstructions, ArithInstructions, AssertionInstructions,
        AssignmentInstructions, BinaryInstructions, BitwiseInstructions, CanonicityInstructions,
        ComparisonInstructions, ControlFlowInstructions, ConversionInstructions,
        DecompositionInstructions, DivisionInstructions, EqualityInstructions, FieldInstructions,
        NativeInstructions, PublicInputInstructions, RangeCheckInstructions,
        ScalarFieldInstructions, UnsafeConversionInstructions, ZeroInstructions,
    },
    types::{AssignedBit, AssignedNative, InnerValue, Instantiable},
    utils::util::{big_to_fe, fe_to_big, modulus},
};

#[derive(Debug, Clone)]
/// A gadget that implements all basic operations on the Native field:
/// - Assignments
/// - Assertions
/// - Arithmetic
/// - Binary
/// - Comparison
/// - ControlFlow
/// - Conversions
/// - Decomposition
/// - Equality
pub struct NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    core_decomposition_chip: CoreDecomposition,
    /// The underlying native field arithmetic chip.
    pub native_chip: NativeArith,
    constrained_cells: Rc<RefCell<HashMap<AssignedNative<F>, BigUint>>>,
    _marker: PhantomData<F>,
}

impl<F, CoreDecomposition, NativeArith> NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    /// Create a new gadget.
    pub fn new(core_decomposition_chip: CoreDecomposition, native_chip: NativeArith) -> Self { unreachable!() 






}

    /// Updates the (strict) upper-bound of the given assigned cell to the
    /// minimum between its current bound and the given `bound`.
    fn update_bound(&self, x: &AssignedNative<F>, bound: BigUint) { unreachable!() 




}
}

impl<F: PrimeField> Instantiable<F> for AssignedByte<F> {
    fn as_public_input(element: &u8) -> Vec<F> { unreachable!() 

}

    fn from_public_input(fields: &[F]) -> Option<u8> { unreachable!() 


}
}

/// This wrapper type on `AssignedNative<F>` is designed to enforce type safety
/// on assigned bytes. It prevents the user from creating an `AssignedByte`
/// without using the designated entry points, which guarantee (with
/// constraints) that the assigned value is indeed in the range [0, 256).
#[derive(Clone, Debug)]
#[must_use]
pub struct AssignedByte<F: PrimeField>(AssignedNative<F>);

impl<F: PrimeField> InnerValue for AssignedByte<F> {
    type Element = u8;

    fn value(&self) -> Value<u8> { unreachable!() 






}
}

impl<F: PrimeField> From<AssignedByte<F>> for AssignedNative<F> {
    fn from(value: AssignedByte<F>) -> Self { unreachable!() 

}
}

impl<F: PrimeField> From<&AssignedByte<F>> for AssignedNative<F> {
    fn from(value: &AssignedByte<F>) -> Self { unreachable!() 

}
}

impl<F: PrimeField> From<AssignedBit<F>> for AssignedByte<F> {
    fn from(value: AssignedBit<F>) -> Self { unreachable!() 

}
}

#[cfg(any(test, feature = "testing"))]
impl<F: PrimeField> Sampleable for AssignedByte<F> {
    fn sample_inner(mut rng: impl RngCore) -> Self::Element {
        rng.r#gen()
    }
}

/// Struct representing bounded elements, i.e. 0 <= value < 2^bound.
#[derive(Clone, Debug)]
pub struct BoundedElement<F: PrimeField> {
    value: F,
    bound: u32,
}

impl<F: PrimeField> BoundedElement<F> {
    /// Creates a new bounded element
    pub fn new(value: F, bound: u32) -> Self { unreachable!() 














}

    /// gets the field value of a BoundedElement
    pub fn field_value(&self) -> F { unreachable!() 

}

    /// gets the bound of a BoundedElement
    pub fn bound(&self) -> u32 { unreachable!() 

}
}

/// This type is designed to enforce type safety on assigned "small" values.
/// It prevents the user from creating an `AssignedBounded` without using the
/// designated entry points, which guarantee (with constraints) that the
/// assigned value is in the desired range, `[0, 2^bound)`.
#[derive(Clone, Debug)]
pub struct AssignedBounded<F: PrimeField> {
    value: AssignedNative<F>,
    bound: u32,
}

impl<F: PrimeField> AssignedBounded<F> {
    /// CAUTION: use only if you know what you are doing!
    ///
    /// This function converts an `AssignedNative` to an `AssignedBounded`
    /// *without* adding any constraint to guarantee the number respects the
    /// bound.
    ///
    /// *It should be used only when the input x is already rangechecked
    pub(crate) fn to_assigned_bounded_unsafe(x: &AssignedNative<F>, bound: u32) -> Self { unreachable!() 






}

    /// gets the bound of an AssignedBounded
    pub fn bound(&self) -> u32 { unreachable!() 

}
}

impl<F: PrimeField> InnerValue for AssignedBounded<F> {
    type Element = BoundedElement<F>;

    fn value(&self) -> Value<BoundedElement<F>> { unreachable!() 


}
}

impl<F, CoreDecomposition, NativeArith> RangeCheckInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>
        + AssignmentInstructions<F, AssignedBit<F>>
        + ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + BinaryInstructions<F>
        + EqualityInstructions<F, AssignedNative<F>>
        + ControlFlowInstructions<F, AssignedNative<F>>,
{
    fn assign_lower_than_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<F>,
        bound: &BigUint,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 












}

    fn assert_lower_than_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        bound: &BigUint,
    ) -> Result<(), Error> { unreachable!() 


























}
}

impl<F, CoreDecomposition, NativeArith> ComparisonInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>
        + AssignmentInstructions<F, AssignedBit<F>>
        + ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + BinaryInstructions<F>
        + EqualityInstructions<F, AssignedNative<F>>
        + ControlFlowInstructions<F, AssignedNative<F>>,
{
    // This constant must not exceed F::NUM_BITS - 2. This restriction derives from
    // the assumption that the following condition holds true:
    //
    //     x <  y    ==> 0 < y - x < 2^MAX_BOUND_IN_BITS
    //
    // This implies that the difference x - y should not wrap around in the field,
    // ensuring it remains less than 2^MAX_BOUND_IN_BITS.
    const MAX_BOUND_IN_BITS: u32 = F::NUM_BITS - 2;

    fn bounded_of_element(
        &self,
        layouter: &mut impl Layouter<F>,
        n: usize,
        x: &AssignedNative<F>,
    ) -> Result<AssignedBounded<F>, Error> { unreachable!() 










}

    fn element_of_bounded(
        &self,
        _layouter: &mut impl Layouter<F>,
        bounded: &AssignedBounded<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    /// Returns `true` iff the given assigned element is strictly lower than the
    /// given bound.
    fn lower_than_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBounded<F>,
        y: F,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 
















































}

    fn lower_than(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBounded<F>,
        y: &AssignedBounded<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 





































}

    fn leq(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBounded<F>,
        y: &AssignedBounded<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 







}

    /// Returns `true` iff the given assigned element is greater than or equal
    /// to the given bound.
    fn geq(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBounded<F>,
        y: &AssignedBounded<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 


}
}

impl<F, CoreDecomposition, NativeArith> DivisionInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>
        + AssignmentInstructions<F, AssignedBit<F>>
        + ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + BinaryInstructions<F>
        + EqualityInstructions<F, AssignedNative<F>>
        + ControlFlowInstructions<F, AssignedNative<F>>,
{
}

/// Instructions for constraining bytes as public inputs.
impl<F, CoreDecomposition, NativeArith> PublicInputInstructions<F, AssignedByte<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith:
        PublicInputInstructions<F, AssignedNative<F>> + ArithInstructions<F, AssignedNative<F>>,
{
    fn as_public_input(
        &self,
        _layouter: &mut impl Layouter<F>,
        assigned: &AssignedByte<F>,
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 

}

    fn constrain_as_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        assigned: &AssignedByte<F>,
    ) -> Result<(), Error> { unreachable!() 


}

    fn assign_as_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<u8>,
    ) -> Result<AssignedByte<F>, Error> { unreachable!() 






}
}

impl<F, CD, NA, Assigned> CommittedInstanceInstructions<F, Assigned> for NativeGadget<F, CD, NA>
where
    F: PrimeField,
    CD: CoreDecompositionInstructions<F>,

    NA: CommittedInstanceInstructions<F, AssignedNative<F>>
        + ArithInstructions<F, AssignedNative<F>>,
    Assigned: Instantiable<F> + Into<AssignedNative<F>>,
{
    fn constrain_as_committed_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        assigned: &Assigned,
    ) -> Result<(), Error> { unreachable!() 



}
}

/// The set of circuit instructions for assignment of bytes.
impl<F, CoreDecomposition, NativeArith> AssignmentInstructions<F, AssignedByte<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    fn assign(
        &self,
        layouter: &mut impl Layouter<F>,
        byte: Value<u8>,
    ) -> Result<AssignedByte<F>, Error> { unreachable!() 




}

    fn assign_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        constant: u8,
    ) -> Result<AssignedByte<F>, Error> { unreachable!() 


}

    fn assign_many(
        &self,
        layouter: &mut impl Layouter<F>,
        values: &[Value<u8>],
    ) -> Result<Vec<AssignedByte<F>>, Error> { unreachable!() 







}
}

/// The set of AssertionInstructions for bytes.
impl<F, CoreDecomposition, NativeArith> AssertionInstructions<F, AssignedByte<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    fn assert_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        byte1: &AssignedByte<F>,
        byte2: &AssignedByte<F>,
    ) -> Result<(), Error> { unreachable!() 



}

    fn assert_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        byte1: &AssignedByte<F>,
        byte2: &AssignedByte<F>,
    ) -> Result<(), Error> { unreachable!() 



}

    fn assert_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        byte: &AssignedByte<F>,
        constant: u8,
    ) -> Result<(), Error> { unreachable!() 


}

    fn assert_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        byte: &AssignedByte<F>,
        constant: u8,
    ) -> Result<(), Error> { unreachable!() 


}
}

/// The set of EqualityInstructions for bytes.
impl<F, CoreDecomposition, NativeArith> EqualityInstructions<F, AssignedByte<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith:
        ArithInstructions<F, AssignedNative<F>> + EqualityInstructions<F, AssignedNative<F>>,
{
    fn is_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        byte1: &AssignedByte<F>,
        byte2: &AssignedByte<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 



}

    fn is_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        byte1: &AssignedByte<F>,
        byte2: &AssignedByte<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 



}

    fn is_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        byte: &AssignedByte<F>,
        constant: u8,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 


}

    fn is_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        byte: &AssignedByte<F>,
        constant: u8,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 


}
}

impl<F: PrimeField, const N: usize> AssertionInstructions<F, [AssignedByte<F>; N]>
    for NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>>
{
    fn assert_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &[AssignedByte<F>; N],
        y: &[AssignedByte<F>; N],
    ) -> Result<(), Error> { unreachable!() 

}

    fn assert_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &[AssignedByte<F>; N],
        y: &[AssignedByte<F>; N],
    ) -> Result<(), Error> { unreachable!() 








}

    fn assert_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &[AssignedByte<F>; N],
        constant: [u8; N],
    ) -> Result<(), Error> { unreachable!() 



}

    fn assert_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &[AssignedByte<F>; N],
        constant: [u8; N],
    ) -> Result<(), Error> { unreachable!() 








}
}

/// Conversion from AssignedNative to AssignedByte.
impl<F, CoreDecomposition, NativeArith>
    ConversionInstructions<F, AssignedNative<F>, AssignedByte<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    fn convert_value(&self, x: &F) -> Option<u8> { unreachable!() 








}

    fn convert(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
    ) -> Result<AssignedByte<F>, Error> { unreachable!() 













}
}

/// Conversion from AssignedByte to AssignedNative.
impl<F, CoreDecomposition, NativeArith>
    ConversionInstructions<F, AssignedByte<F>, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    fn convert_value(&self, x: &u8) -> Option<F> { unreachable!() 

}

    fn convert(
        &self,
        _layouter: &mut impl Layouter<F>,
        byte: &AssignedByte<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 


}
}

/// Unsafe conversion from AssignedNative to AssignedByte.
impl<F, CoreDecomposition, NativeArith>
    UnsafeConversionInstructions<F, AssignedNative<F>, AssignedByte<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    /// CAUTION: use only if you know what you are doing!
    ///
    /// This function converts an `AssignedNative` to an `AssignedByte`
    /// *without* adding any constraint to guarantee the "byteness" of the
    /// assigned value.
    ///
    /// *It should be used only when the input x is already guaranteed to be a
    /// byte*
    fn convert_unsafe(
        &self,
        _layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
    ) -> Result<AssignedByte<F>, Error> { unreachable!() 










}
}

/// The set of circuit instructions for decomposition operations.
impl<F, CoreDecomposition, NativeArith> DecompositionInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>
        + ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + AssignmentInstructions<F, AssignedBit<F>>
        + BinaryInstructions<F>
        + EqualityInstructions<F, AssignedNative<F>>
        + ControlFlowInstructions<F, AssignedNative<F>>,
    NativeGadget<F, CoreDecomposition, NativeArith>: CanonicityInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedBit<F>>
        + AssignmentInstructions<F, AssignedBit<F>>
        + BinaryInstructions<F>
        + EqualityInstructions<F, AssignedNative<F>>
        + ControlFlowInstructions<F, AssignedNative<F>>,
{
    fn assigned_to_le_bits(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        nb_bits: Option<usize>,
        enforce_canonical: bool,
    ) -> Result<Vec<AssignedBit<F>>, Error> { unreachable!() 



























}

    fn assigned_to_le_bytes(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        nb_bytes: Option<usize>,
    ) -> Result<Vec<AssignedByte<F>>, Error> { unreachable!() 




































}

    fn assigned_to_le_chunks(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        nb_bits_per_chunk: usize,
        nb_chunks: Option<usize>,
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 








}

    fn sgn0(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 


























}
}

// Inherit F Public Input Instructions.
impl<F, CoreDecomposition, NativeArith> PublicInputInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith:
        PublicInputInstructions<F, AssignedNative<F>> + ArithInstructions<F, AssignedNative<F>>,
{
    fn as_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        assigned: &AssignedNative<F>,
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 

}

    fn constrain_as_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        assigned: &AssignedNative<F>,
    ) -> Result<(), Error> { unreachable!() 

}

    fn assign_as_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}
}

// Inherit F Assignment Instructions.
impl<F, CoreDecomposition, NativeArith> AssignmentInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    fn assign(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn assign_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        constant: F,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn assign_many(
        &self,
        layouter: &mut impl Layouter<F>,
        value: &[Value<F>],
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 

}
}

// Inherit Bit Public Input Instructions.
impl<F, CoreDecomposition, NativeArith> PublicInputInstructions<F, AssignedBit<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith:
        PublicInputInstructions<F, AssignedBit<F>> + ArithInstructions<F, AssignedNative<F>>,
{
    fn as_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        assigned: &AssignedBit<F>,
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 

}

    fn constrain_as_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        assigned: &AssignedBit<F>,
    ) -> Result<(), Error> { unreachable!() 

}

    fn assign_as_public_input(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<bool>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}
}

// Inherit Bit Assignment Instructions.
impl<F, CoreDecomposition, NativeArith> AssignmentInstructions<F, AssignedBit<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>
        + AssignmentInstructions<F, AssignedBit<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>,
{
    fn assign(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<bool>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn assign_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        constant: bool,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn assign_many(
        &self,
        layouter: &mut impl Layouter<F>,
        values: &[Value<bool>],
    ) -> Result<Vec<AssignedBit<F>>, Error> { unreachable!() 







}
}

// Inherit F Assertion Instructions.
impl<F, CoreDecomposition, NativeArith> AssertionInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    fn assert_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        y: &AssignedNative<F>,
    ) -> Result<(), Error> { unreachable!() 











}

    fn assert_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        y: &AssignedNative<F>,
    ) -> Result<(), Error> { unreachable!() 

}

    fn assert_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        constant: F,
    ) -> Result<(), Error> { unreachable!() 

}

    fn assert_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        constant: F,
    ) -> Result<(), Error> { unreachable!() 

}
}

// Inherit Bit Assertion Instructions.
impl<F, CoreDecomposition, NativeArith> AssertionInstructions<F, AssignedBit<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>> + AssertionInstructions<F, AssignedBit<F>>,
{
    fn assert_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
        y: &AssignedBit<F>,
    ) -> Result<(), Error> { unreachable!() 

}

    fn assert_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
        y: &AssignedBit<F>,
    ) -> Result<(), Error> { unreachable!() 

}

    fn assert_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
        constant: bool,
    ) -> Result<(), Error> { unreachable!() 

}

    fn assert_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
        constant: bool,
    ) -> Result<(), Error> { unreachable!() 

}
}

// Inherit Arith Instructions.
impl<F, CoreDecomposition, NativeArith> ArithInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>,
{
    fn linear_combination(
        &self,
        layouter: &mut impl Layouter<F>,
        terms: &[(F, AssignedNative<F>)],
        constant: F,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn mul(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        y: &AssignedNative<F>,
        multiplying_constant: Option<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn div(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        y: &AssignedNative<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn inv(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn inv0(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn add_and_mul(
        &self,
        layouter: &mut impl Layouter<F>,
        a_and_x: (F, &AssignedNative<F>),
        b_and_y: (F, &AssignedNative<F>),
        c_and_z: (F, &AssignedNative<F>),
        k: F,
        m: F,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn add_constants(
        &self,
        layouter: &mut impl Layouter<F>,
        xs: &[AssignedNative<F>],
        constants: &[F],
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 

}
}

// Inherit Conversion Instructions to AssignedBit.
impl<F, CoreDecomposition, NativeArith> ConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>
        + ConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>,
{
    fn convert_value(&self, x: &F) -> Option<bool> { unreachable!() 

}

    fn convert(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 







}
}

// Inherit Conversion Instructions from AssignedBit.
impl<F, CoreDecomposition, NativeArith> ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>
        + ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>,
{
    fn convert_value(&self, x: &bool) -> Option<F> { unreachable!() 

}

    fn convert(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 



}
}

// Inherit Binary Instructions.
impl<F, CoreDecomposition, NativeArith> BinaryInstructions<F>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>> + BinaryInstructions<F>,
{
    fn and(
        &self,
        layouter: &mut impl Layouter<F>,
        bits: &[AssignedBit<F>],
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn or(
        &self,
        layouter: &mut impl Layouter<F>,
        bits: &[AssignedBit<F>],
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn xor(
        &self,
        layouter: &mut impl Layouter<F>,
        bits: &[AssignedBit<F>],
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn not(
        &self,
        layouter: &mut impl Layouter<F>,
        b: &AssignedBit<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}
}

// Inherit F Equality Instructions.
impl<F, CoreDecomposition, NativeArith> EqualityInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith:
        ArithInstructions<F, AssignedNative<F>> + EqualityInstructions<F, AssignedNative<F>>,
{
    fn is_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        y: &AssignedNative<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn is_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        y: &AssignedNative<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn is_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        constant: F,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn is_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        constant: F,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}
}

// Implement Bit Equality Instructions.
impl<F, CoreDecomposition, NativeArith> EqualityInstructions<F, AssignedBit<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>> + EqualityInstructions<F, AssignedBit<F>>,
{
    fn is_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
        y: &AssignedBit<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn is_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
        y: &AssignedBit<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn is_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
        constant: bool,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn is_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedBit<F>,
        constant: bool,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}
}

// Inherit Zero Instructions.
impl<F, CoreDecomposition, NativeArith> ZeroInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: ArithInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedNative<F>>
        + EqualityInstructions<F, AssignedNative<F>>,
{
}

// Inherit F ControlFlow Instructions.
impl<F, CoreDecomposition, NativeArith> ControlFlowInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith:
        ArithInstructions<F, AssignedNative<F>> + ControlFlowInstructions<F, AssignedNative<F>>,
{
    fn select(
        &self,
        layouter: &mut impl Layouter<F>,
        bit: &AssignedBit<F>,
        x: &AssignedNative<F>,
        y: &AssignedNative<F>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

}

    fn cond_swap(
        &self,
        layouter: &mut impl Layouter<F>,
        cond: &AssignedBit<F>,
        x: &AssignedNative<F>,
        y: &AssignedNative<F>,
    ) -> Result<(AssignedNative<F>, AssignedNative<F>), Error> { unreachable!() 

}
}

// Inherit Bit ControlFlow Instructions.
impl<F, CoreDecomposition, NativeArith> ControlFlowInstructions<F, AssignedBit<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith:
        ArithInstructions<F, AssignedNative<F>> + ControlFlowInstructions<F, AssignedBit<F>>,
{
    fn select(
        &self,
        layouter: &mut impl Layouter<F>,
        bit: &AssignedBit<F>,
        x: &AssignedBit<F>,
        y: &AssignedBit<F>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn cond_swap(
        &self,
        layouter: &mut impl Layouter<F>,
        bit: &AssignedBit<F>,
        x: &AssignedBit<F>,
        y: &AssignedBit<F>,
    ) -> Result<(AssignedBit<F>, AssignedBit<F>), Error> { unreachable!() 

}
}

// Implement Byte ControlFlow Instructions.
impl<F, CoreDecomposition, NativeArith> ControlFlowInstructions<F, AssignedByte<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith:
        ArithInstructions<F, AssignedNative<F>> + ControlFlowInstructions<F, AssignedNative<F>>,
{
    fn select(
        &self,
        layouter: &mut impl Layouter<F>,
        bit: &AssignedBit<F>,
        x: &AssignedByte<F>,
        y: &AssignedByte<F>,
    ) -> Result<AssignedByte<F>, Error> { unreachable!() 


}

    fn cond_swap(
        &self,
        layouter: &mut impl Layouter<F>,
        cond: &AssignedBit<F>,
        x: &AssignedByte<F>,
        y: &AssignedByte<F>,
    ) -> Result<(AssignedByte<F>, AssignedByte<F>), Error> { unreachable!() 




}
}

// Inherit Field Instructions.
impl<F, CoreDecomposition, NativeArith> FieldInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: FieldInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedBit<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + EqualityInstructions<F, AssignedBit<F>>,
{
    fn order(&self) -> BigUint { unreachable!() 

}
}

// Implement Scalar Field Instructions.
impl<F, CoreDecomposition, NativeArith> ScalarFieldInstructions<F>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: CanonicityInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedBit<F>>
        + EqualityInstructions<F, AssignedBit<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>
        + AssignmentInstructions<F, AssignedBit<F>>
        + BinaryInstructions<F>,
{
    type Scalar = AssignedNative<F>;
}

// Inherit Canonicity Instructions.
impl<F, CoreDecomposition, NativeArith> CanonicityInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: CanonicityInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedBit<F>>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + EqualityInstructions<F, AssignedBit<F>>,
{
    fn le_bits_lower_than(
        &self,
        layouter: &mut impl Layouter<F>,
        bits: &[AssignedBit<F>],
        bound: BigUint,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}

    fn le_bits_geq_than(
        &self,
        layouter: &mut impl Layouter<F>,
        bits: &[AssignedBit<F>],
        bound: BigUint,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

}
}

// Implement Native Instructions.
impl<F, CoreDecomposition, NativeArith> NativeInstructions<F>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: CanonicityInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedBit<F>>
        + EqualityInstructions<F, AssignedBit<F>>
        + ControlFlowInstructions<F, AssignedBit<F>>
        + BinaryInstructions<F>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>,
{
}

// Implement Bitwise Instructions.
impl<F, CoreDecomposition, NativeArith> BitwiseInstructions<F, AssignedNative<F>>
    for NativeGadget<F, CoreDecomposition, NativeArith>
where
    F: PrimeField,
    CoreDecomposition: CoreDecompositionInstructions<F>,
    NativeArith: CanonicityInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedBit<F>>
        + EqualityInstructions<F, AssignedBit<F>>
        + ControlFlowInstructions<F, AssignedBit<F>>
        + BinaryInstructions<F>
        + UnsafeConversionInstructions<F, AssignedNative<F>, AssignedBit<F>>
        + ConversionInstructions<F, AssignedBit<F>, AssignedNative<F>>,
{
}

// Circuit implementation for NativeGadget based on the
// P2RDecompositionChip and the NativeChip
#[cfg(any(test, feature = "testing"))]
impl<F: PrimeField> FromScratch<F> for NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>> {
    // The circuit config is simply the P2RDecompositionConfig since this contains a
    // NativeConfig as well
    type Config = P2RDecompositionConfig;

    fn new_from_scratch(config: &Self::Config) -> Self {
        let max_bit_len = 8;
        let native_chip = NativeChip::new_from_scratch(&config.native_config);
        let core_decomposition_chip = P2RDecompositionChip::new(config, &max_bit_len);
        NativeGadget::new(core_decomposition_chip, native_chip)
    }

    fn load_from_scratch(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        self.native_chip.load_from_scratch(layouter)?;
        self.core_decomposition_chip.load(layouter)
    }

    fn configure_from_scratch(
        meta: &mut ConstraintSystem<F>,
        instance_columns: &[Column<Instance>; 2],
    ) -> Self::Config {
        let advice_columns: [_; NB_ARITH_COLS] = core::array::from_fn(|_| meta.advice_column());
        let fixed_columns: [_; NB_ARITH_FIXED_COLS] = core::array::from_fn(|_| meta.fixed_column());

        let native_config =
            NativeChip::configure(meta, &(advice_columns, fixed_columns, *instance_columns));
        // Use hard-coded value for nr of range check cols in test
        let pow2range_config = Pow2RangeChip::configure(meta, &advice_columns[1..=4]);

        P2RDecompositionConfig {
            native_config,
            pow2range_config,
        }
    }
}

#[cfg(test)]
mod tests {
    use midnight_curves::Fq as BlsScalar;

    use super::*;
    use crate::instructions::{bitwise, comparison, decomposition, division, range_check};

    macro_rules! test {
        ($module:ident, $operation:ident) => {
            #[test]
            fn $operation() {
                $module::tests::$operation::<
                    BlsScalar,
                    AssignedNative<BlsScalar>,
                    NativeGadget<BlsScalar, P2RDecompositionChip<BlsScalar>, NativeChip<BlsScalar>>,
                    NativeGadget<BlsScalar, P2RDecompositionChip<BlsScalar>, NativeChip<BlsScalar>>,
                >("native_gadget_bls");
            }
        };
    }

    test!(decomposition, test_bit_decomposition);
    test!(decomposition, test_byte_decomposition);
    test!(decomposition, test_sgn0);

    macro_rules! test {
        ($module:ident, $operation:ident) => {
            #[test]
            fn $operation() {
                $module::tests::$operation::<
                    BlsScalar,
                    AssignedNative<BlsScalar>,
                    NativeGadget<BlsScalar, P2RDecompositionChip<BlsScalar>, NativeChip<BlsScalar>>,
                >("native_gadget_bls");
            }
        };
    }

    test!(comparison, test_lower_and_greater);
    test!(comparison, test_assert_bounded_element);
    test!(range_check, test_assert_lower_than_fixed);
    test!(division, test_div_rem);

    test!(bitwise, test_band);
    test!(bitwise, test_bor);
    test!(bitwise, test_bxor);
    test!(bitwise, test_bnot);
}
