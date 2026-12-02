//! Types and operation that are usefull for computing in-circuit the Keccak-f
//! permutation

use ff::PrimeField;
use midnight_proofs::circuit::Value;

use crate::{
    constants::{KECCAK_ABSORB_LANES, KECCAK_WIDTH},
    packed_chip::utils::{AssignedSpreadBits, SpreadBits},
};

/// Struct representing the state of the Keccak permutation in spread form
#[derive(Clone, Debug, Default)]
pub(super) struct KeccakState {
    pub(super) inner: [[Value<SpreadBits>; KECCAK_WIDTH]; KECCAK_WIDTH],
}

impl KeccakState {
    


















}

/// Struct representing an assigned Keccak state. This is the assigned variant
/// of [`KeccakState`].
#[derive(Clone, Debug)]
pub struct AssignedKeccakState<F: PrimeField> {
    pub(crate) inner: [[AssignedSpreadBits<F>; KECCAK_WIDTH]; KECCAK_WIDTH],
}

impl<F: PrimeField> AssignedKeccakState<F> {
    /// Access the inner value of the assigned state if it exists
    pub(super) fn value(&self) -> KeccakState { unreachable!() 




}

    


















}

impl<F: PrimeField> AssignedKeccakState<F> {
    















}

/// Struct representing the c values. The values are computed as
/// c[i] = a[i][0] + ... + a[i][4]. We also keep the left rotation of
/// cs for computing the D values later.
#[derive(Clone, Debug)]
pub(super) struct Cs {
    cs: [Value<SpreadBits>; KECCAK_WIDTH],
    rot_cs: [Value<SpreadBits>; KECCAK_WIDTH],
}

/// Assigned Variant of [`Cs`]
#[derive(Clone, Debug)]
pub(super) struct AssignedCs<F: PrimeField> {
    pub(super) cs: [AssignedSpreadBits<F>; KECCAK_WIDTH],
    pub(super) rot_cs: [AssignedSpreadBits<F>; KECCAK_WIDTH],
}

impl<F: PrimeField> AssignedCs<F> {
    /// Access the inner value of the [`AssignedCs`] if it exists
    pub(super) fn value(&self) -> Cs { unreachable!() 



}
}

impl KeccakState {
    























    


























    






























    

























}
