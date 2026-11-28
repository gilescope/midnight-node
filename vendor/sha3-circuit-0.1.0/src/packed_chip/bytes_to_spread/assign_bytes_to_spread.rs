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
    /// Helper function that takes as input 8 (dense) bytes [b0..b7] and the
    /// combined spread word (spread(b7b6..b0)) and applies the constraints
    /// to assert they are consistent.
    ///
    /// On input b0,...,b7 and denoting the spread values ~bi,
    /// the layout is as follows:
    ///
    /// |offset| recomposition | intermediate |   l0   | ... |   l3   |
    /// |------|---------------|--------------|--------|-----|--------|
    /// |   0  |      X        |       X      |   b7   | ... |   b4   |
    /// |   1  |     ~r1       |       0      |  ~b7   | ... |  ~b4   |
    /// |   2  |      X        |       X      |   b3   | ... |   b0   |
    /// |   3  |     ~r2       |     ~r1      |  ~b3   | ... |  ~b0   |
    ///
    /// The following constraints are applied:
    /// 1. (8, bi, ~bi) in table
    /// 2. intermediate at offset 1 is 0
    /// 3. intermediate at offset 3 = recomposition at offset 1
    /// 4. 8^32 * 0 + 8^24 * b7 + 8^16 * b6 + 8^8 * b5 + 8^0 * b4 = ~r1
    /// 5. 8^32 * ~r1 + 8^24 * b3 + 8^16 * b2 + 8^8 * b1 + 8^0 * b0 = ~r2
    ///
    ///
    /// The function returns:
    /// 1. the assigned result (~r2).
    /// 2. the assigned dense bytes ([b0, ..., b7])
    pub(crate) fn assign_bytes_and_spread(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        bytes: &[Value<DenseBits>; KECCAK_BYTES_PER_LANE],
        lane: &Value<SpreadBits>,
    ) -> Result<
        (
            AssignedSpreadBits<F>,
            [AssignedDenseBits<F>; KECCAK_BYTES_PER_LANE],
        ),
        Error,
    > { unreachable!() 




























































































}

    /// Takes as input a spread lane and converts it to dense bytes.
    ///
    /// It simply calls [`Self::assign_bytes_and_spread_helper`]
    /// to assigned the dense bytes and apply the constraints, and
    /// copy constraints the result w.r.t. the given input.
    ///
    /// It assumes the spread bits have no accumulated error.
    pub(crate) fn convert_spread_lane_to_bytes(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        input_lane: &AssignedSpreadBits<F>,
    ) -> Result<[AssignedDenseBits<F>; KECCAK_BYTES_PER_LANE], Error> { unreachable!() 






















}
}
