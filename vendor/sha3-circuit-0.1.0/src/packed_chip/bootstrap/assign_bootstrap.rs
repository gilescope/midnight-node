//! Module to assign values for bootstraping  spread bits of the form
//! w = a_1b_1c_1 a_2b_2c_2 ..... a_mb_mc_m

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Region, Value},
    plonk::Error,
};

use crate::packed_chip::{
    utils::{AssignedSpreadBits, SpreadBits},
    PackedChip,
};

#[repr(usize)]
/// Representation of the result of the bootstraping.
/// Depending on the binary operations, we might want to return the low or
/// middle bits.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum BPart {
    // we never need the high bits
    H = 0,
    M = 1,
    L = 2,
}

// NOTE: the next functions can be merged but it seems cleaner to repeat some
// code
impl<F: PrimeField> PackedChip<F> {
    

























































































    
























































































}
