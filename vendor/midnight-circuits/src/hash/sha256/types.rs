use midnight_proofs::{circuit::Layouter, plonk::Error};

use crate::{
    field::AssignedNative,
    hash::sha256::utils::{spread, u32_in_be_limbs},
    instructions::{ControlFlowInstructions, FieldInstructions},
    types::AssignedBit,
    CircuitField,
};

/// An assigned value in plain (non-spreaded) form, guaranteed to be in the
/// range [0, 2^L).
#[derive(Clone, Debug)]
pub(super) struct AssignedPlain<F: CircuitField, const L: usize>(pub AssignedNative<F>);

/// An assigned value in spreaded form, it is guaranteed to be the spreaded form
/// of a value in the range [0, 2^L).
#[derive(Clone, Debug)]
pub(super) struct AssignedSpreaded<F: CircuitField, const L: usize>(pub AssignedNative<F>);

/// A pair of assigned plain-spreaded values guaranteed to be consistent.
/// The plain value is also guaranteed to be in the range [0, 2^L).
#[derive(Clone, Debug)]
pub(super) struct AssignedPlainSpreaded<F: CircuitField, const L: usize> {
    pub(super) plain: AssignedPlain<F, L>,
    pub(super) spreaded: AssignedSpreaded<F, L>,
}

/// The assigned spreaded values of 10-9-11-2 limbs (in big-endian) for the
/// register A of 32 bits. Input type of Σ₀(A).
/// The limb sizes are chosen to make the rotations required for Σ₀ efficient.
#[derive(Clone, Debug)]
pub(super) struct LimbsOfA<F: CircuitField> {
    pub(super) combined: AssignedPlainSpreaded<F, 32>,
    pub(super) spreaded_limb_10: AssignedSpreaded<F, 10>,
    pub(super) spreaded_limb_09: AssignedSpreaded<F, 9>,
    pub(super) spreaded_limb_11: AssignedSpreaded<F, 11>,
    pub(super) spreaded_limb_02: AssignedSpreaded<F, 2>,
}

/// The assigned spreaded values of 7-12-2-5-6 limbs (in big-endian) for the
/// register E of 32 bits. Input type of Σ₁(E).
/// The limb sizes are chosen to make the rotations required for Σ₁ efficient.
#[derive(Clone, Debug)]
pub(super) struct LimbsOfE<F: CircuitField> {
    pub(super) combined: AssignedPlainSpreaded<F, 32>,
    pub(super) spreaded_limb_07: AssignedSpreaded<F, 7>,
    pub(super) spreaded_limb_12: AssignedSpreaded<F, 12>,
    pub(super) spreaded_limb_02: AssignedSpreaded<F, 2>,
    pub(super) spreaded_limb_05: AssignedSpreaded<F, 5>,
    pub(super) spreaded_limb_06: AssignedSpreaded<F, 6>,
}

/// The assigned values of 12-1x3-7-3-4-3 limbs (in big-endian) for the
/// word W of 32 bits. Input type of σ₀(W) and σ₁(W).
/// The limb sizes are chosen to make the rotations required for σ₀ and σ₁
/// efficient.
#[derive(Clone, Debug)]
pub(super) struct AssignedMessageWord<F: CircuitField> {
    pub(super) combined_plain: AssignedPlain<F, 32>,
    pub(super) spreaded_w_12: AssignedSpreaded<F, 12>,
    pub(super) spreaded_w_1a: AssignedSpreaded<F, 1>,
    pub(super) spreaded_w_1b: AssignedSpreaded<F, 1>,
    pub(super) spreaded_w_1c: AssignedSpreaded<F, 1>,
    pub(super) spreaded_w_07: AssignedSpreaded<F, 7>,
    pub(super) spreaded_w_3a: AssignedSpreaded<F, 3>,
    pub(super) spreaded_w_04: AssignedSpreaded<F, 4>,
    pub(super) spreaded_w_3b: AssignedSpreaded<F, 3>,
}

/// The assigned values of the state vector (A, B, C, D, E, F, G, H).
/// They are provided and updated in each compression round.
#[derive(Clone, Debug)]
pub(super) struct CompressionState<F: CircuitField> {
    pub(super) a: LimbsOfA<F>,
    pub(super) b: AssignedPlainSpreaded<F, 32>,
    pub(super) c: AssignedPlainSpreaded<F, 32>,
    pub(super) d: AssignedPlain<F, 32>,
    pub(super) e: LimbsOfE<F>,
    pub(super) f: AssignedPlainSpreaded<F, 32>,
    pub(super) g: AssignedPlainSpreaded<F, 32>,
    pub(super) h: AssignedPlain<F, 32>,
}

impl<F: CircuitField, const N: usize> AssignedPlain<F, N> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        c: u32,
    ) -> Result<Self, Error> { unreachable!() 


}
}

impl<F: CircuitField, const N: usize> AssignedSpreaded<F, N> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        c: u32,
    ) -> Result<Self, Error> { unreachable!() 


}
}

impl<F: CircuitField, const N: usize> AssignedPlainSpreaded<F, N> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        c: u32,
    ) -> Result<Self, Error> { unreachable!() 




}
}

impl<F: CircuitField> LimbsOfA<F> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        constant: u32,
    ) -> Result<Self, Error> { unreachable!() 








}

    pub(super) fn plain(&self) -> AssignedPlain<F, 32> { unreachable!() 

}
}

impl<F: CircuitField> LimbsOfE<F> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        constant: u32,
    ) -> Result<Self, Error> { unreachable!() 









}

    pub(super) fn plain(&self) -> AssignedPlain<F, 32> { unreachable!() 

}
}

impl<F: CircuitField> CompressionState<F> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        [a, b, c, d, e, f, g, h]: [u32; 8],
    ) -> Result<Self, Error> { unreachable!() 










}

    pub(super) fn plain(self) -> [AssignedPlain<F, 32>; 8] { unreachable!() 










}
}

impl<F: CircuitField, const N: usize> AssignedPlain<F, N> {
    pub(super) fn select(
        layouter: &mut impl Layouter<F>,
        cf_chip: &impl ControlFlowInstructions<F, AssignedNative<F>>,
        bit: &AssignedBit<F>,
        x: &Self,
        y: &Self,
    ) -> Result<Self, Error> { unreachable!() 

}
}

impl<F: CircuitField, const N: usize> AssignedSpreaded<F, N> {
    pub(super) fn select(
        layouter: &mut impl Layouter<F>,
        cf_chip: &impl ControlFlowInstructions<F, AssignedNative<F>>,
        bit: &AssignedBit<F>,
        x: &Self,
        y: &Self,
    ) -> Result<Self, Error> { unreachable!() 

}
}

impl<F: CircuitField, const N: usize> AssignedPlainSpreaded<F, N> {
    pub(super) fn select(
        layouter: &mut impl Layouter<F>,
        cf_chip: &impl ControlFlowInstructions<F, AssignedNative<F>>,
        bit: &AssignedBit<F>,
        x: &Self,
        y: &Self,
    ) -> Result<Self, Error> { unreachable!() 



}
}

impl<F: CircuitField> LimbsOfA<F> {
    pub(super) fn select(
        layouter: &mut impl Layouter<F>,
        cf_chip: &impl ControlFlowInstructions<F, AssignedNative<F>>,
        bit: &AssignedBit<F>,
        x: &Self,
        y: &Self,
    ) -> Result<Self, Error> { unreachable!() 








































}
}

impl<F: CircuitField> LimbsOfE<F> {
    pub(super) fn select(
        layouter: &mut impl Layouter<F>,
        cf_chip: &impl ControlFlowInstructions<F, AssignedNative<F>>,
        bit: &AssignedBit<F>,
        x: &Self,
        y: &Self,
    ) -> Result<Self, Error> { unreachable!() 


















































}
}

impl<F: CircuitField> CompressionState<F> {
    pub(super) fn select(
        layouter: &mut impl Layouter<F>,
        cf_chip: &impl ControlFlowInstructions<F, AssignedNative<F>>,
        bit: &AssignedBit<F>,
        x: &Self,
        y: &Self,
    ) -> Result<Self, Error> { unreachable!() 



















}
}
