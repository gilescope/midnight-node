use midnight_proofs::{circuit::Layouter, plonk::Error};

use crate::{
    field::AssignedNative,
    hash::sha512::utils::{spread, u64_in_be_limbs},
    instructions::FieldInstructions,
    utils::util::u128_to_fe,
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

/// The assigned spreaded values of 13-12-5-6-13-13-2 limbs (in big-endian) for
/// the register A of 64 bits. Input type of Σ₀(A).
/// The limb sizes are chosen to make the rotations required for Σ₀ efficient.
#[derive(Clone, Debug)]
pub(super) struct LimbsOfA<F: CircuitField> {
    pub(super) combined: AssignedPlainSpreaded<F, 64>,
    pub(super) spreaded_limb_13a: AssignedSpreaded<F, 13>,
    pub(super) spreaded_limb_12: AssignedSpreaded<F, 12>,
    pub(super) spreaded_limb_05: AssignedSpreaded<F, 5>,
    pub(super) spreaded_limb_06: AssignedSpreaded<F, 6>,
    pub(super) spreaded_limb_13b: AssignedSpreaded<F, 13>,
    pub(super) spreaded_limb_13c: AssignedSpreaded<F, 13>,
    pub(super) spreaded_limb_02: AssignedSpreaded<F, 2>,
}

/// The assigned spreaded values of 13-10-13-10-4-13-1 limbs (in big-endian) for
/// the register E of 64 bits. Input type of Σ₁(E).
/// The limb sizes are chosen to make the rotations required for Σ₁ efficient.
#[derive(Clone, Debug)]
pub(super) struct LimbsOfE<F: CircuitField> {
    pub(super) combined: AssignedPlainSpreaded<F, 64>,
    pub(super) spreaded_limb_13a: AssignedSpreaded<F, 13>,
    pub(super) spreaded_limb_10a: AssignedSpreaded<F, 10>,
    pub(super) spreaded_limb_13b: AssignedSpreaded<F, 13>,
    pub(super) spreaded_limb_10b: AssignedSpreaded<F, 10>,
    pub(super) spreaded_limb_04: AssignedSpreaded<F, 4>,
    pub(super) spreaded_limb_13c: AssignedSpreaded<F, 13>,
    pub(super) spreaded_limb_01: AssignedSpreaded<F, 1>,
}

/// The assigned values of 3-13-13-13-3-11-1-1-5-1 limbs (in big-endian) for the
/// word W of 64 bits. Input type of σ₀(W) and σ₁(W).
/// The limb sizes are chosen to make the rotations required for σ₀ and σ₁
/// efficient.
#[derive(Clone, Debug)]
pub(super) struct AssignedMessageWord<F: CircuitField> {
    pub(super) combined_plain: AssignedPlain<F, 64>,
    pub(super) spreaded_w_03a: AssignedSpreaded<F, 3>,
    pub(super) spreaded_w_13a: AssignedSpreaded<F, 13>,
    pub(super) spreaded_w_13b: AssignedSpreaded<F, 13>,
    pub(super) spreaded_w_13c: AssignedSpreaded<F, 13>,
    pub(super) spreaded_w_03b: AssignedSpreaded<F, 3>,
    pub(super) spreaded_w_11: AssignedSpreaded<F, 11>,
    pub(super) spreaded_w_01a: AssignedSpreaded<F, 1>,
    pub(super) spreaded_w_01b: AssignedSpreaded<F, 1>,
    pub(super) spreaded_w_05: AssignedSpreaded<F, 5>,
    pub(super) spreaded_w_01c: AssignedSpreaded<F, 1>,
}

/// The assigned values of the state vector (A, B, C, D, E, F, G, H).
/// They are provided and updated in each compression round.
#[derive(Clone, Debug)]
pub(super) struct CompressionState<F: CircuitField> {
    pub(super) a: LimbsOfA<F>,
    pub(super) b: AssignedPlainSpreaded<F, 64>,
    pub(super) c: AssignedPlainSpreaded<F, 64>,
    pub(super) d: AssignedPlain<F, 64>,
    pub(super) e: LimbsOfE<F>,
    pub(super) f: AssignedPlainSpreaded<F, 64>,
    pub(super) g: AssignedPlainSpreaded<F, 64>,
    pub(super) h: AssignedPlain<F, 64>,
}

impl<F: CircuitField, const N: usize> AssignedPlain<F, N> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        c: u64,
    ) -> Result<Self, Error> { unreachable!() 


}
}

impl<F: CircuitField, const N: usize> AssignedSpreaded<F, N> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        c: u64,
    ) -> Result<Self, Error> { unreachable!() 




}
}

impl<F: CircuitField, const N: usize> AssignedPlainSpreaded<F, N> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        c: u64,
    ) -> Result<Self, Error> { unreachable!() 




}
}

impl<F: CircuitField> LimbsOfA<F> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        constant: u64,
    ) -> Result<Self, Error> { unreachable!() 












}

    pub(super) fn plain(&self) -> AssignedPlain<F, 64> { unreachable!() 

}
}

impl<F: CircuitField> LimbsOfE<F> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        constant: u64,
    ) -> Result<Self, Error> { unreachable!() 












}

    pub(super) fn plain(&self) -> AssignedPlain<F, 64> { unreachable!() 

}
}

impl<F: CircuitField> CompressionState<F> {
    pub(super) fn fixed(
        layouter: &mut impl Layouter<F>,
        field_chip: &impl FieldInstructions<F, AssignedNative<F>>,
        [a, b, c, d, e, f, g, h]: [u64; 8],
    ) -> Result<Self, Error> { unreachable!() 










}

    pub(super) fn plain(self) -> [AssignedPlain<F, 64>; 8] { unreachable!() 










}
}
