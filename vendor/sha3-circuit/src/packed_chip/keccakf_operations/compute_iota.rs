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
}
