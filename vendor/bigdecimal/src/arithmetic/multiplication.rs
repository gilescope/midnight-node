//! Routines for multiplying numbers
//!
#![allow(dead_code)]
#![allow(clippy::identity_op)]

use stdlib::num::NonZeroU64;
use num_traits::AsPrimitive;

use crate::*;
use crate::rounding::{NonDigitRoundingData, InsigData};

use super::log10;

use crate::bigdigit::{
    radix::{RadixType, RadixPowerOfTen, RADIX_u64, RADIX_10_u8, RADIX_10p19_u64},
    endian::{Endianness, LittleEndian, BigEndian},
    digitvec::{DigitVec, DigitSlice},
};

type BigDigitVec = DigitVec<RADIX_u64, LittleEndian>;
type BigDigitVecBe = DigitVec<RADIX_u64, BigEndian>;
type BigDigitSliceU64<'a> = DigitSlice<'a, RADIX_u64, LittleEndian>;

type BigDigitVecP19 = DigitVec<RADIX_10p19_u64, LittleEndian>;
type BigDigitSliceP19<'a> = DigitSlice<'a, RADIX_10p19_u64, LittleEndian>;

type SmallDigitVec = DigitVec<RADIX_10_u8, LittleEndian>;

const BASE2_BIGINT_MUL_THRESHOLD: u64 = 128;


pub(crate) fn multiply_decimals_with_context<'a, A, B>(
    dest: &mut BigDecimal,
    a: A,
    b: B,
    ctx: &Context,
) where
    A: Into<BigDecimalRef<'a>>,
    B: Into<BigDecimalRef<'a>>,
{ unreachable!() 




}









/// Store product of 'a' & 'b' into dest, only calculating 'prec' number of digits
///
/// Use 'rounding' information to round at requested position.
/// The 'assume_trailing_zeros' parameter determines proper rounding technique if
/// 'a' & 'b' are partial numbers, where trailing insignificant digits may or may
/// not be zero.
///
pub(crate) fn multiply_slices_with_prec_into_p19_z(
    dest: &mut WithScale<BigDigitVecP19>,
    a: BigDigitSliceP19,
    b: BigDigitSliceP19,
    prec: NonZeroU64,
    rounding: NonDigitRoundingData,
    assume_trailing_zeros: bool,
) { unreachable!() 































































































































}



/// Calculate dest = a * b to at most 'prec' number of bigdigits, truncating (not rounding)
/// the results.
///
/// The scale of these vector/slices is number of *bigdigits*, not number of digits.
///
/// Returns the number of 'skipped' bigdigits in the result.
///
pub(crate) fn mul_scaled_slices_truncating_into<R, E, EA, EB>(
    dest: &mut WithScale<DigitVec<R, E>>,
    a: WithScale<DigitSlice<'_, R, EA>>,
    b: WithScale<DigitSlice<'_, R, EB>>,
    prec: u64,
) -> usize
where
    R: RadixType,
    E: Endianness,
    EA: Endianness,
    EB: Endianness,
{ unreachable!() 












































}


















#[cfg(test)]
mod test {
    use super::*;
    include!("multiplication.tests.rs");
}
