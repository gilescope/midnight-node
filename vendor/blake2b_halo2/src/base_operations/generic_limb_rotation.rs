use super::*;
use crate::base_operations::types::blake2b_word::AssignedBlake2bWord;
use crate::base_operations::types::byte::AssignedByte;
use crate::base_operations::types::row::AssignedRow;
use ff::PrimeField;
use midnight_proofs::circuit::Value;

/// This gate rotates the limbs of a number to the right and uses copy constrains to ensure that
/// the rotation is correct. It's used in our circuit to implement 16-bit, 24-bit and 32-bit rotations.
#[derive(Clone, Debug)]
pub(crate) struct LimbRotation {
    q_decompose: Selector,
}

impl LimbRotation {
    pub(crate) fn configure(q_decompose: Selector) -> Self {
        Self { q_decompose }
    }

    













































    









}
