//! Module to assign values for bootstraping  spread bits of the form
//! w = a_1b_1c_1 a_2b_2c_2 ..... a_mb_mc_m

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Chip, Region, Value},
    plonk::Error,
};

use crate::packed_chip::{
    utils::{AssignedSpreadBits, SpreadBits},
    PackedChip, SPREAD_BASE_BITS,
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
    /// Given as input spread bits with small error (msbs are 0)
    /// w = 0b_1c_1 0b_2c_2 ..... 0b_mc_m
    /// it decomposes the word into clean spread bits
    /// b = 00b_1_00b_2_.....00b_m (middle bits).
    /// c = 00c_1_00c_2_.....00c_m (low bits).
    /// depending on the [`BPart`] given as output along with its rotation
    ///
    /// The layout is as follows:
    /// | res |  acc   |     limbs       |
    /// |-----|--------|-----------------|
    /// |  b  |  acc0  |  ...limbs_b...  |
    /// |  c  |  acc1  |  ...limbs_c...  |
    ///
    /// The following constraints are applied:
    ///
    /// 1. b is a valid spread word (via limb decomposition of limbs_b)
    /// 2. c is a valid spread word (via limb decomposition of limbs_c)
    /// 3. acc0 = b (equality constraint)
    /// 4. acc1 = c + 2acc0 (should equal the input w)
    ///
    /// The output is either b or c and is defined by `output`
    /// (in this case it should always be [`BPart::L`])
    ///
    /// # Note
    ///
    /// The acc1 cell is *not copy constraint from some previous value* but
    /// rather directly assigned. Additional constraints are used to further
    /// constraint the result in place.
    ///
    /// For example, to compute C = A1 xor ... xor A5 we need to imopose an
    /// additional constraint *on the same cell* s.t. spreadC = sum Ai.
    /// This is equivalent to first computing spreadC as a spreadword with error
    /// and then bootstraping it.
    pub(crate) fn assign_bootstrap2(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        w: &Value<SpreadBits>,
        rot: usize,
        output: BPart,
    ) -> Result<AssignedSpreadBits<F>, Error> { unreachable!() 















































}

    /// This is exactly like [`PackedChip::assign_bootstrap2`] but handles the
    /// general case of up to two "corrupted" bits
    ///
    /// The input is
    /// w = a_1b_1c_1 a_2b_2c_2 ..... a_mb_mc_m
    /// and is decomposed to
    ///
    /// a = 00a_1_00a_2_.....00a_m (high bits).
    /// b = 00b_1_00b_2_.....00b_m (middle bits).
    /// c = 00c_1_00c_2_.....00c_m (low bits).
    /// The output is one of the values with (possibly) the rotation
    ///
    /// The layout is as follows:
    /// | res |  acc   |     limbs       |
    /// |-----|--------|-----------------|
    /// |  a  |  acc0  |  ...limbs_a...  |
    /// |  b  |  acc1  |  ...limbs_b...  |
    /// |  c  |  acc2  |  ...limbs_c...  |
    ///
    /// The following constraints are applied:
    ///
    /// 1. a is a valid spread word (via limb decomposition of limbs_a)
    /// 2. b, is a valid spread word (via limb decomposition of limbs_b)
    /// 3. c, is a valid spread word (via limb decomposition of limbs_c)
    /// 4. acc1 = b + 2 acc0 (b + 2a)
    /// 5. acc2 = c + 2 acc1 (c + 2b + 4acc0 = c + 2b + 4a)
    /// 6. acc0 = a (equality constraint)
    ///
    /// Recall that the input *is not equality constrained* and should be
    /// further constraint.
    pub(crate) fn assign_bootstrap3(
        &self,
        region: &mut Region<'_, F>,
        offset: usize,
        w: &Value<SpreadBits>,
        rot: usize,
        output: BPart,
    ) -> Result<AssignedSpreadBits<F>, Error> { unreachable!() 


















































}
}
