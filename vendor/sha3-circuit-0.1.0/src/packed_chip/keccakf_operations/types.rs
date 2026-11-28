//! Types and operation that are usefull for computing in-circuit the Keccak-f
//! permutation

use ff::PrimeField;
use midnight_proofs::circuit::Value;

use crate::{
    constants::{KECCAK_ABSORB_LANES, KECCAK_NUM_LANES, KECCAK_WIDTH},
    packed_chip::utils::{AssignedSpreadBits, SpreadBits},
};

/// Struct representing the state of the Keccak permutation in spread form
#[derive(Clone, Debug, Default)]
pub(super) struct KeccakState {
    pub(super) inner: [[Value<SpreadBits>; KECCAK_WIDTH]; KECCAK_WIDTH],
}

impl KeccakState {
    /// Creates a state from a reference of an array slice of spread bits.
    /// The (i,j)-th element is created as lanes[5 * i + j].
    fn from_lanes(lanes: &[Value<SpreadBits>; KECCAK_NUM_LANES]) -> Self { unreachable!() 















}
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

    /// Creates a state from a reference to an array of spread bits. The
    /// (i,j)-th element is created as lanes[5 * i + j].
    /// This is the same as the `from_lanes` for [`KeccakState`] but for
    /// assigned values.
    pub(super) fn from_lanes(lanes: &[AssignedSpreadBits<F>; KECCAK_NUM_LANES]) -> Self { unreachable!() 













}
}

impl<F: PrimeField> AssignedKeccakState<F> {
    /// This operation is simply a permutation of the lanes. No in-circuit
    /// operations are needed. The permutation is given by the formula:
    /// new_state[j][2i + 3j] = state[i][j]
    pub(super) fn compute_pi(&self) -> AssignedKeccakState<F> { unreachable!() 











}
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
    /// Adds the values a[i][0] + ... + a[i][4] to compute the spread
    /// form of c[i] *with error*.
    ///
    /// # NOTES
    ///
    /// This *does not* add the term from the IV of the previous round which is
    /// handled independently.
    pub(super) fn compute_cs_with_error(&self) -> [Value<SpreadBits>; KECCAK_WIDTH] { unreachable!() 














}

    /// Computes the new values a[i][j] = a[i][j] + c[x-1] + rotc[x+1].
    ///
    /// # NOTES
    ///
    /// This *does not* add the term from the IV of the previous round which is
    /// handled independently
    pub(super) fn compute_theta_with_error(&self, cs: Cs) -> KeccakState { unreachable!() 


















}

    /// computing the value for the chi step which computes
    /// a[i][j] = a[i][j] xor (not a[i+1][j] and a[i+2][j])
    ///
    /// Computes the new values:
    /// a[i][j] = 2*a[i][j] + (ones - a[i+1][j] + a[i+2][j]).
    pub(super) fn compute_chi_with_error(&self) -> KeccakState { unreachable!() 























}

    /// Absorbs new message blocks to the state.
    ///
    /// Concretely, given a [`KECCAK_ABSORB_LANES`]-length message, it modifies
    /// the state as: if i+5j < 17 then a[i][j] = a[i][j] + M[i + 5j]
    ///
    /// We "shift" the absorbed message via mul2 because this happens during the
    /// chi step. In this steps the result is in the middle bits so we shift
    /// to xor-with-error with the middle bits.
    pub(super) fn absorb_with_error(
        &self,
        ms: &[Value<SpreadBits>; KECCAK_ABSORB_LANES],
    ) -> KeccakState { unreachable!() 













}
}
