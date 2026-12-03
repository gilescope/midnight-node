//! Module implementing subtraction intrinsics.

use crate::{int::I256, uint::U256};
use core::mem::MaybeUninit;

#[inline]
pub fn sub2(r: &mut U256, a: &U256) { unreachable!() 



}

#[inline]
pub fn sub3(r: &mut MaybeUninit<U256>, a: &U256, b: &U256) {
    let (lo, carry) = a.low().overflowing_sub(*b.low());
    let hi = a.high().wrapping_sub(carry as _).wrapping_sub(*b.high());

    r.write(U256::from_words(hi, lo));
}

#[inline]
pub fn usubc(r: &mut MaybeUninit<U256>, a: &U256, b: &U256) -> bool { unreachable!() 






}

#[inline]
pub fn isubc(r: &mut MaybeUninit<I256>, a: &I256, b: &I256) -> bool { unreachable!() 



}
