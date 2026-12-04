//! Computes the chi step in circuit.
//!
//! The chi step consists of computing the new state by
//! changing A[i][j] --> A[i][j] xor (not A[i+1][j] and A[i+2][j]).
//!
//! In spread forms, this corresponds to the *middle bit* of the computation
//!
//! changing A[i][j] --> 2 * A[i][j] + (spread(1..1) - A[i+1][j] + A[i+2][j]).
//! - spread(1..1) - A[i+1][j] --> to negation
//! - spread(1..1) - A[i+1][j] + A[i+2][j] --> add to get the AND on middle bits
//! - 2 * A[i][j] --> shift the value by one position to align with the AND
//!   result
//! - 2 * A[i][j] + (spread(1..1) - A[i+1][j] + A[i+2][j]) --> final result on
//!   middle bits
//!
//! If this is the last round, we optionally absorb messages for the next
//! permutation. Each permutation abosrbs 17 lanes by computing A[i][j] =
//! A[i][j] + M[i + 5*j]. The corresponding spread operation becomes
//!
//! A[i][j] --> 2 * (A[i][j] xor M[i + 5*j] + (spread(1..1) - A[i+1][j] +
//! A[i+2][j]).

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Chip, Region},
    plonk::Error,
};

use super::{types::AssignedKeccakState, COMPUTE_CHI_OFFSET_START};
use crate::{
    constants::{KECCAK_ABSORB_LANES, KECCAK_NUM_LANES, KECCAK_NUM_ROUNDS, KECCAK_WIDTH},
    packed_chip::{
        bootstrap::assign_bootstrap::BPart,
        keccakf_operations::ROWS_PER_ROUND,
        utils::{AssignedSpreadBits, SpreadBits},
        PackedChip,
    },
};

impl<F: PrimeField> PackedChip<F> {
}
