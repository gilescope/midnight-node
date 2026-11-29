//! Computes the very last iota step in circuit. This consists of computing the
//! new state by changing A[0][0] to A[0][0] xor RC[24].
//!
//! This is done only in the very last round since the iota step is done
//! together with the theta step of the *next round*.

use ff::PrimeField;
use midnight_proofs::{
    circuit::Region,
    plonk::Error,
};

use super::types::AssignedKeccakState;
use crate::

packed_chip::PackedChip
;

impl<F: PrimeField> PackedChip<F> {
    

































































}
