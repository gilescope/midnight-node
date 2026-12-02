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
    /// Assigns constants *without enabling any constraint*.
    fn assign_dc_constants_helper(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        constants: &[F; NUM_LIMBS],
    ) -> Result<[AssignedCell<F, F>; NUM_LIMBS], Error> { unreachable!() 













}

    /// Assigns constants *without enabling the lookup constraint*.
    /// The constraint is enabled during the spread rangecheck.
    // we make it public in super only to be able to access it for testing
    pub(super) fn assign_dc_constants(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        constants: &[F; NUM_LIMBS],
    ) -> Result<[AssignedCell<F, F>; NUM_LIMBS], Error> { unreachable!() 




}

    /// Helper function that assigns *without constraining* an
    /// [`AssignedDecomposedSpread`] when given as input a u64 lane. The
    /// function assings in a single row:
    ///
    /// |   F   |   F   |  A  |   A   | ... |   A   |
    /// ---------------------------------------------
    /// | tag_1 | tag_2 | res | limb1 | ... | limbk |
    ///
    /// The decomposition structure (limb sizes) is defined by the rotation.
    fn assign_spread_limbs_helper(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        value: &Value<u64>,
        rot: usize,
    ) -> Result<AssignedDecomposedSpread<F>, Error> { unreachable!() 










































































}

    /// Assigns limbs of a lane (u64) to be decomposed in spread form.
    /// The decomposition structure (limb sizes) is defined by the rotation.
    ///
    /// # NOTE
    ///
    /// This call does *only constrains* the limbs to be in the correct range
    /// and should never be used. Use
    /// [`PackedChip::assign_spread_decomposition`] to also make the limbs
    /// consistent with the result.
    ///
    /// We make it public in super only to be able to access it for testing.
    pub(super) fn assign_spread_limbs(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        value: &Value<u64>,
        rot: usize,
    ) -> Result<AssignedDecomposedSpread<F>, Error> { unreachable!() 




}

    /// Assigns a lane (u64) to be decomposed in spread form.
    /// The decomposition structure (limb sizes) is defined by the rotation.
    /// If `rotate` is true, the rotated word is constraint.
    /// | tag_1 | tag_2 | res | limb_1 | ... | limb_6 | c_1  | ... | c_6  |
    /// |-------|-------|-----|--------|-----|--------|------|-----|------|
    /// |  t_1  |  t_2  |  r  |   l_1  | ... |  l_6   | c_1  | ... | c_6  |
    pub(crate) fn assign_spread_decomposition(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        value: &Value<u64>,
        rot: usize,
    ) -> Result<AssignedDecomposedSpread<F>, Error> { unreachable!() 







}

    /// Assigns the rotation of a decomposed lane (u64) on the next row.
    /// | tag_1 | tag_2 | res | limb_1 | ... | limb_6 | c_1  | ... | c_6  |
    /// |-------|-------|-----|--------|-----|--------|------|-----|------|
    /// |   X   |   X   |  X  |   X    | ... |   X    |  X   | ... |  X   |
    /// |   X   |   X   | rot |   X    | ... |   X    | c_1' | ... | c_6' |
    ///
    /// Precondition: the first row is already assigned with
    /// decomposition of the initial word.
    pub(crate) fn assign_rotation_next_row(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        value: &Value<u64>,
        rot: usize,
    ) -> Result<AssignedSpreadBits<F>, Error> { unreachable!() 















}
}
