//! Module to assign a spread lane by 8 assigned (dense) bytes.

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Chip, Region, Value},
    plonk::Error,
};

use crate::{
    constants::KECCAK_BYTES_PER_LANE,
    packed_chip::{
        utils::{AssignedDenseBits, AssignedSpreadBits, DenseBits, SpreadBits},
        PackedChip,
    },
};

impl<F: PrimeField> PackedChip<F> {

}
