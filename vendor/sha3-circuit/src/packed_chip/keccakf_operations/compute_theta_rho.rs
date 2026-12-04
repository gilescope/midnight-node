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
}

impl<F: PrimeField> PackedChip<F> {
}
