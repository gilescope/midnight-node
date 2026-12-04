//! decomposes a (64bit) lane to limbs ammenable to rotations.

use ff::PrimeField;
use midnight_proofs::{
    circuit::{AssignedCell, Chip, Region, Value},
    plonk::Error,
};

use super::{
    rotation::{get_spread_limb_coefficients, limb_size_tags},
    types::{AssignedDecomposedSpread, DecomposedSpread},
};
use crate::packed_chip::{
    utils::{AssignedSpreadBits, SpreadBits},
    PackedChip, NUM_FULL_LIMBS, NUM_LIMBS,
};

impl<F: PrimeField> PackedChip<F> {





}
