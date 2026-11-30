/* SPDX-License-Identifier: MIT OR Apache-2.0 */
use crate::support::{CastFrom, CastInto, Float, HInt, Int, MinInt, NarrowingDiv};

#[inline]
pub fn fmod<F: Float>(x: F, y: F) -> F
where
    F::Int: HInt,
    <F::Int as HInt>::D: NarrowingDiv,
{ unreachable!() 







































}

/// Given the bits of a finite float, return a tuple of
///  - the mantissa with the implicit bit (0 if subnormal, 1 otherwise)
///  - the additional exponent past 1, (0 for subnormal, 0 or more otherwise)
fn into_sig_exp<F: Float>(mut bits: F::Int) -> (F::Int, u32) { unreachable!() 







}

/// Compute the remainder `(x * 2.pow(e)) % y` without overflow.
fn reduction<F>(mut x: F::Int, e: u32, y: F::Int) -> F::Int
where
    F: Float,
    F::Int: HInt,
    <<F as Float>::Int as HInt>::D: NarrowingDiv,
{ unreachable!() 













































}
