//! pow implementation

use stdlib::num::NonZeroU64;

use crate::*;

use super::log10;
use super::multiplication::{
    multiply_decimals_with_context,
    multiply_slices_with_prec_into_p19_z,
};

use bigdigit::digitvec::{DigitVec, DigitSlice};
use bigdigit::radix::{RadixType, RadixPowerOfTen, RADIX_u64, RADIX_10p19_u64};
use bigdigit::endian::{Endianness, LittleEndian};

use arithmetic::multiplication::mul_scaled_slices_truncating_into;


/// Compute bd**exp using exponentiation by squaring algorithm, while maintaining the
/// precision specified in ctx (the number of digits would otherwise explode).
///
/// Algorithm comes from https://en.wikipedia.org/wiki/Exponentiation_by_squaring
pub(crate) fn impl_powi_with_context<'a>(
    bd: impl Into<BigDecimalRef<'a>>,
    exp: i64,
    ctx: &Context,
) -> BigDecimal { unreachable!() 

}

/// Calculate BigDecimalRef `bd` to power of signed integer, using context
/// to set precision
fn powi_with_context(
    bd: BigDecimalRef,
    exp: i64,
    ctx: &Context,
) -> BigDecimal { unreachable!() 


















}


/// Calculate BigDecimalRef `bd` to power of positive integer, using context
/// to set precision
///
/// The case where exp==0 (therefore result is 1) must be handled
/// before calling this pow impl
fn pow_u64_with_context(
    bd: BigDecimalRef,
    exp: u64,
    ctx: &Context,
) -> BigDecimal { unreachable!() 




















































































































































}

/// Simple implementation of exponentiation-by-squaring,
/// with no precision/rounding involved
fn pow_u64_no_context(bd: BigDecimalRef, exp: u64) -> BigDecimal { unreachable!() 






























}

#[cfg(not(has_unsigned_abs))]
fn unsigned_abs(n: i64) -> u64 { unreachable!() 





}

#[cfg(has_unsigned_abs)]
#[allow(clippy::incompatible_msrv)]
fn unsigned_abs(n: i64) -> u64 { unreachable!() 

}

/// Struct housing the 'margin' information for calculating the required
/// precision while doing sequential multiplications for pow
///
/// Currently uses a naive scheme: calculating the widest required
/// margin, and multiplying the number of multiplications by that width.
/// Then we linearly decrease the margin so we end up near the requested
/// precision by the time we get to the final product.
///
struct RunningPrecision {
    /// Minimum precision
    min: u64,
    /// Current margin
    margin: u64,
    /// number of digits to decrease each time `next()` is called
    margin_per_mul: u64,
}

impl RunningPrecision {
    /// Create from requiring 'prec' digits of precision of digits^exp
    fn new<'a, R: RadixPowerOfTen, E: Endianness>(
        digits: DigitSlice<'a, R, E>,
        exp: NonZeroU64,
        prec: NonZeroU64,
    ) -> Self { unreachable!() 
































}

    /// update margin and return precision
    fn next(&mut self) -> u64 { unreachable!() 


}
}

#[cfg(test)]
mod test {
    use super::*;

    include!("pow.tests.rs");
}
