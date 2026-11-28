//! Computes the theta and rho step in circuit.
//!
//! The theta step consists of computing the new state by
//! changing A[i][j] to A[i][j] xor D[i] where D[i] = C[i-1] xor rotl(C[i+1],1)
//! and C[i] = xor_j A[i][j].
//!
//! In this step, we also compute the iota step of the previous round (if it is
//! not the first). This is done by computing A[0][0] = A[0][0] + RC[round]. We
//! do this by adding the RC[round]
//!
//! 1. in the computation of C: C[0] = xor_j A[0][j] xor RC[round].
//! 2. in the computation of A[0][0]: A[0][0] = A[0][0] xor D[0] xor RC[round].
//!
//! The rho step consists of taking rotations of the output of the theta step.
//! When computing the state after theta, we decompose in a way that computing
//! rotations is easy and we directly return the rotated new state.

// NOTE: Rotations are implemented by recomputing a (rotated) recomposition on
// a new row. This leads to ~30 rows per round. An alternative approach is by
// computing the rotation in the same row and assign the result in adv1 column.
// This can be done in two ways:
//
// 1. add more fixed columns (1 per limb) and do a new linear combination with
// the new coefficients.
// 2. add [`NUM_LIMBS`] new constraints, one for each of the possibles limb
// combinations. For any assignment, two of these can be used to compute both
// the normal and the rotated word.
//
// The reason these are not implemented is that it will require more fixed
// columns (in the second case this corresponds to selectors which *do not*
// implement compression).
//
// Finally, note that for these optimizations, the iota step would need to
// happen at the end of the round since we don't have the extra advice columns
// to assign the RC[round] value, leading to 2 more rows per round.

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Chip, Region},
    plonk::Error,
};

use super::{
    types::{AssignedCs, AssignedKeccakState},
    COMPUTE_C_OFFSET_START,
};
use crate::{
    constants::{KECCAK_LANE_SIZE, KECCAK_NUM_LANES, KECCAK_WIDTH, RHO_ROTATAIONS, ROUND_CST},
    packed_chip::{
        bootstrap::assign_bootstrap::BPart,
        keccakf_operations::{COMPUTE_THETA_OFFSET_START, ROWS_PER_ROUND},
        utils::SpreadBits,
        PackedChip,
    },
};

impl<F: PrimeField> PackedChip<F> {
    /// Given as input a keccak state, it computes the state after applying the
    /// theta and rho steps.
    ///
    /// Concretely, it computes
    ///
    /// - c[0],...,c[4] and the corresponding 1-rotations
    /// - a[i][j] = a[i][j] xor c[i-1] xor rotl(c[i+1],1)
    ///
    /// It outputs the rotated state, that is, given
    /// a state the function outputs the assigned state
    /// rho(theta(state))
    ///
    /// It also does the previous round iota operation which corresponds to
    /// A[0][0] = A[0][0] xor RC[r].
    ///
    /// Assigns the following values:
    ///
    /// | offset | dc_res  |  adv0   |  adv1   |  acc   |   limbs   |
    /// |--------|---------|---------|---------|--------|-----------|
    /// |    0   |  c0h    | a[0,0]  |  a[0,1] | acc0   |    ...    |
    /// |    1   |  c0m    | a[0,2]  |  a[0,3] | acc1   |    ...    |
    /// |    2   |  c0l    | a[0,4]  |    RC   | c0_err |    ...    |
    /// |    3   |  rot    |    X    |    X    |  X     |     X     |
    /// |        |   .     |    .    |    .    |  .     |     .     |
    /// |        |   .     |    .    |    .    |  .     |     .     |
    /// |        |   .     |    .    |    .    |  .     |     .     |
    /// |   16   |  c4h    | a[4,0]  |  a[4,1] | acc0   |    ...    |
    /// |   17   |  c4m    | a[4,2]  |  a[4,3] | acc1   |    ...    |
    /// |   18   |  c4l    | a[4,4]  |    0    | c4_err |    ...    |
    /// |   19   |  rot    |    X    |    X    |  X     |    ...    |
    /// |--------|---------|---------|---------|--------|-----------|
    /// |   20   |  a0,0h  |    X    |    X    | acc0   |    ...    |
    /// |   21   |  a0,0m  | a0,0old |   c4    | acc1   |    ...    |
    /// |   22   |  a0,0l  |  rotc1  |   RC    | acc2   |    ...    |
    /// |   23   |  rota00 |    X    |    X    |  X     |    ...    |
    /// |   24   |  a0,1m  | a0,1old |   c4    | acc0   |    ...    |
    /// |   25   |  a0,1l  |  rotc1  |    0    | acc1   |    ...    |
    /// |   26   |  rota01 |    X    |    X    |  X     |    ...    |
    /// |        |   .     |    .    |    .    |  .     |     .     |
    /// |        |   .     |    .    |    .    |  .     |     .     |
    /// |        |   .     |    .    |    .    |  .     |     .     |
    /// |   93   |  a4,4m  | a0,1old |   c3    | acc0   |    ...    |
    /// |   94   |  a4,4l  |  rotc0  |    0    | acc1   |    ...    |
    /// |   95   |  rota44 |    X    |    X    |  X     |    ...    |
    /// |--------|---------|---------|---------|--------|-----------|
    // NOTE: this could be given as two separate functions but it seems clearer to
    // inspect them together
    pub(super) fn compute_theta_rho(
        &self,
        region: &mut Region<'_, F>,
        round: usize,
        state: &AssignedKeccakState<F>,
    ) -> Result<AssignedKeccakState<F>, Error> { unreachable!() 























































































































}
}

impl<F: PrimeField> PackedChip<F> {
    /// Given as input a keccak state, compute [c0,...,c4] and the corresponding
    /// 1-rotations.
    ///
    /// Assigns the following values:
    ///
    /// | offset | dc_res  |  adv0   |  adv1  |  acc    |   limbs   |
    /// |--------|---------|---------|--------|---------|-----------|
    /// |   0    |  c0h    | a[0,0]  | a[0,1] | acc0    |    ...    |
    /// |   1    |  c0m    | a[0,2]  | a[0,3] | acc1    |    ...    |
    /// |   2    |  c0l    | a[0,4]  |   RC   | c0_err  |    ...    |
    /// |   3    |  rot    |    X    |   X    |   X     |    ...    |
    /// |        |   .     |    .    |   .    |   .     |     .     |
    /// |        |   .     |    .    |   .    |   .     |     .     |
    /// |        |   .     |    .    |   .    |   .     |     .     |
    /// |  16    |  c4h    | a[4,0]  | a[4,1] | acc0    |    ...    |
    /// |  17    |  c4m    | a[4,2]  | a[4,3] | acc1    |    ...    |
    /// |  18    |  c4l    | a[4,4]  |   0    | c4_err  |    ...    |
    /// |  19    |  rot    |    X    |   X    |   X     |    ...    |
    ///
    ///
    /// cih, cim, cil are the h, m and l bits of the value ci_err that contains
    /// the error term after the XOR operations.
    /// The following constraints are applied:
    ///     1. ci_err = sum_{j=0}^4 a[i,j] + RC/0
    ///     2. cil is the bootstrapped value of ci_err
    ///     3. the state values a[i,j], RC/0 are copy constrainted
    ///     4. rot is the 1 left rotation of the value represented in c4l
    fn compute_c(
        &self,
        region: &mut Region<'_, F>,
        round: usize,
        state: &AssignedKeccakState<F>,
    ) -> Result<AssignedCs<F>, Error> { unreachable!() 






























































































}
}
