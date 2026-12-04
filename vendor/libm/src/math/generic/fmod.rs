/* SPDX-License-Identifier: MIT OR Apache-2.0 */
use crate::support::{CastFrom, CastInto, Float, HInt, Int, MinInt, NarrowingDiv};

#[inline]
pub fn fmod<F: Float>(x: F, y: F) -> F
where
    F::Int: HInt,
    <F::Int as HInt>::D: NarrowingDiv,
{ unreachable!() 







































}


