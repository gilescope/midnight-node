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

pub fn impl_multiply_decimals_with_context(
    dest: &mut BigDecimal,
    a: BigDecimalRef,
    b: BigDecimalRef,
    ctx: &Context,
) { unreachable!() 
























































}

pub(crate) fn multiply_scaled_u64_into_decimal(
    dest: &mut BigDecimal,
    a: WithScale<u64>,
    b: WithScale<u64>,
    prec: NonZeroU64,
    rounding_data: NonDigitRoundingData,
) { unreachable!() 











































}

/// Multiply digits in slices a and b, ignoring all factors that come from
/// digits "below" the given index (which is stored at index 0 in the dest)
///
/// ```ignore
///     a₀ a₁ a₂ a₃ ...
///  b₀| 0  1  2  3
///  b₁| 1  2  3  4   <- indexes in vector of the 'full' product
///  b₂| 2  3  4  5 ...
///  ```
///  If given idx '3', `dest[0] = a₁b₂ + a₂b₁ + a₃b₀` and `dest[1] = a₂b₂+...` etc
///
/// Carrying from lower digits is not calculated, so care must be given
/// to ensure data enough digits are provided.
///
pub(crate) fn multiply_at_product_index<R, E, EA, EB>(
    dest: &mut DigitVec<R, E>,
    a: DigitSlice<R, EA>,
    b: DigitSlice<R, EB>,
    idx: usize,
) where
    R: RadixType,
    E: Endianness,
    EA: Endianness,
    EB: Endianness,
{ unreachable!() 
























}


pub(crate) fn multiply_at_idx_into<R: RadixType>(
    dest: &mut DigitVec<R, LittleEndian>,
    a: DigitSlice<R, LittleEndian>,
    b: DigitSlice<R, LittleEndian>,
    idx: usize,
) { unreachable!() 











}

pub(crate) fn multiply_big_int_with_ctx(a: &BigInt, b: &BigInt, ctx: Context) -> WithScale<BigInt> { unreachable!() 





























}

/// Store product of 'a' & 'b' into dest, only calculating 'prec'
/// number of digits
///
/// Use 'rounding' to round at requested position.
/// Assumes 'a' & 'b' are full numbers, so all insignificant digits
/// are zero.
///
pub(crate) fn multiply_slices_with_prec_into_p19(
    dest: &mut WithScale<BigDigitVecP19>,
    a: BigDigitSliceP19,
    b: BigDigitSliceP19,
    prec: NonZeroU64,
    rounding: NonDigitRoundingData
) { unreachable!() 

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

/// Store `a * b` into dest, to limited precision
pub(crate) fn multiply_scaled_u64_slices_with_prec_into(
    dest: &mut WithScale<BigDigitVec>,
    a: WithScale<BigDigitSliceU64>,
    b: WithScale<BigDigitSliceU64>,
    prec: NonZeroU64,
    rounding: NonDigitRoundingData,
) { unreachable!() 














}

/// Calculate the 'backwards' product of a & b, stopping when it can be
/// proven that no further overflow can happen
///
/// Return true if the product after overflow-calculation has all
/// trailing zeros.
///
/// Parameter 'v' here is the pre-calculated "extended" product of a & b,
/// extended meaning it has incorrect insignificant digits that were
/// calculated to add overflow/carrys into the significant digits.
/// This function continues multiplying trailing digits if there is a
/// chance that a rounding.
///
/// 'product_idx' is the index of the true product where v starts
/// (i.e. v[0] corresponds to true_product[product_idx], used here for
/// calculating the insignificant product of a and b, backwards.
///
/// 'digits_to_remove' is the number of digits in v that should be
/// considered insignificant, and may be changed by this function.
///
fn calculate_partial_product_trailing_zeros(
    v: &mut BigDigitVecP19,
    a: BigDigitSliceP19,
    b: BigDigitSliceP19,
    product_idx: usize,
    digits_to_remove: usize,
) -> bool { unreachable!() 








































































































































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


/// split u64 into high and low bits
fn split_u64(x: u64) -> (u64, u64) { unreachable!() 

}

fn mul_split_u64_u64(a: u64, b: u64) -> [u32; 4] { unreachable!() 


}

fn mul_split_u128_to_u32x4(n: u128) -> [u32; 4] { unreachable!() 






}

/// Add carry into dest
#[inline]
fn _apply_carry_u64(dest: &mut [u32], mut idx: usize, mut carry: u64) { unreachable!() 






}

/// Evaluate (a + (b << 64))^2, where a and b are u64's, storing
/// the result as u32's in *dest*, starting at location *idx*
///
/// This is useful for a and b as adjacent big-digits in a big-
/// number, or components of a u128, squared.
///
/// (a + (b << 64))^2 = a^2 + (2 ab) << 64 + (b^2) << 128
///
pub(crate) fn multiply_2_u64_into_u32(
    dest: &mut [u32], mut idx: usize, a: u64, b: u64
) { unreachable!() 




































}

/// dest += ((b<<64) + a) * ((z<<64) + y)
pub(crate) fn _multiply_into_4_u64(
    dest: &mut [u32], idx: usize, a: u64, b: u64, y: u64, z: u64
) { unreachable!() 






























}

/// dest[idx..] += a ** 2
pub(crate) fn _multiply_1_u64_into_u32(
    dest: &mut [u32],
    mut idx: usize,
    a: u64
) { unreachable!() 


















}


/// Evaluate (a + b << 64)^2 and store in dest at location idx
pub(crate) fn _multiply_2_u64_into_u32(
    dest: &mut [u32],
    mut idx: usize,
    a: u64,
    b: u64,
) { unreachable!() 




































}


/// Evaluate z * (a + b << 64) and store in dest at location idx
pub(crate) fn _multiply_3_u64_into_u32(
    dest: &mut [u32],
    mut idx: usize,
    a: u64,
    b: u64,
    z: u64,
) { unreachable!() 



























}


/// dest[idx0..] += (a + (b << 64)) * z
pub(crate) fn multiply_thrup_spread_into(
    dest: &mut [u32],
    idx0: usize,
    a: u32,
    b: u32,
    z: u32,
) { unreachable!() 


























}

/// Multiply two pairs of bigdigits, storing carries into dest,
///
pub(crate) fn multiply_thrup_spread_into_wrapped(
    dest: &mut [u32],
    idx0: usize,
    a: u32,
    b: u32,
    z: u32,
) { unreachable!() 


























}

/// Multiply two pairs of bigdigits, storing carries into dest,
///
/// Used for multiplying `(a + b) * (y + z) => (ay + by + az + bz)`
/// Where (a,b) and (x,y) pairs are consecutive bigdigits.
///
/// Results of the multiplication are stored in 'dest' starting
/// with ay at index 'idx'
///
pub(crate) fn multiply_quad_spread_into(
    dest: &mut [u32],
    idx0: usize,
    a: u32,
    b: u32,
    y: u32,
    z: u32,
) { unreachable!() 






























}

/// multiply_quad_spread_into
///
pub(crate) fn multiply_quad_spread_into_wrapping(
    dest: &mut [u32],
    idx: usize,
    a: u32,
    b: u32,
    y: u32,
    z: u32,
) { unreachable!() 



































}

#[cfg(test)]
mod test {
    use super::*;
    include!("multiplication.tests.rs");
}
