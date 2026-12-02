//! Computes the very last iota step in circuit. This consists of computing the
//! new state by changing A[0][0] to A[0][0] xor RC[24].
//!
//! This is done only in the very last round since the iota step is done
//! together with the theta step of the *next round*.

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Chip, Region},
    plonk::Error,
};

use super::{types::AssignedKeccakState, LAST_IOTA_OFFSET};
use crate::{
    constants::{KECCAK_LANE_SIZE, KECCAK_NUM_ROUNDS, ROUND_CST},
    packed_chip::{bootstrap::assign_bootstrap::BPart, utils::SpreadBits, PackedChip},
};

impl<F: PrimeField> PackedChip<F> {
    /// Given a keccak state, it computes the iota operation which consists of
    /// computing a[0][0] = a[0][0] + RC[round].
    ///
    /// For efficiency reasons, this operation is done during the theta step of
    /// the next round, but we need to do it explicitly at the end of the last
    /// round.
    ///
    /// We use the q_iota gate which adds the elments in adv0 and adv1 spanned
    /// over two rows to constraint the bootstraped output.
    ///
    ///
    /// Assigns the following values:
    ///
    /// | offset | dc_res  |  adv0   |  adv1   |  acc   |   limbs   |
    /// |--------|---------|---------|---------|--------|-----------|
    /// |  4104  |  a00m   | a[0,0]  |  RC[24] | acc0   |    ...    |
    /// |  4105  |  a00l   |    0    |    0    | acc1   |    ...    |
    pub(super) fn compute_last_iota(
        &self,
        region: &mut Region<'_, F>,
        state: &AssignedKeccakState<F>,
    ) -> Result<AssignedKeccakState<F>, Error> { unreachable!() 











































}
}
