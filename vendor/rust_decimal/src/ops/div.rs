use crate::constants::{MAX_SCALE_I32, POWERS_10};
use crate::decimal::{CalculationResult, Decimal};
use crate::ops::common::{Buf12, Buf16, Dec64};

use core::cmp::Ordering;

impl Buf12 {
    // Returns true if successful, else false for an overflow
    fn add32(&mut self, value: u32) -> Result<(), DivError> { unreachable!() 










}

    // Divide a Decimal union by a 32 bit divisor.
    // Self is overwritten with the quotient.
    // Return value is a 32 bit remainder.
    fn div32(&mut self, divisor: u32) -> u32 { unreachable!() 




























}

    // Divide the number by a power constant
    // Returns true if division was successful
    fn div32_const(&mut self, pow: u32) -> bool { unreachable!() 












}
}

impl Buf16 {
    // Does a partial divide with a 64 bit divisor. The divisor in this case must be 64 bits
    // otherwise various assumptions fail (e.g. 32 bit quotient).
    // To assist, the upper 64 bits must be greater than the divisor for this to succeed.
    // Consequently, it will return the quotient as a 32 bit number and overwrite self with the
    // 64 bit remainder.
    #[inline]
    pub(super) fn partial_divide_64(&mut self, divisor: u64) -> u32 { unreachable!() 



































































}

    // Does a partial divide with a 96 bit divisor. The divisor in this case must require 96 bits
    // otherwise various assumptions fail (e.g. 32 bit quotient).
    #[inline]
    pub(super) fn partial_divide_96(&mut self, divisor: &Buf12) -> u32 { unreachable!() 


























































}
}

enum DivError {
    Overflow,
}

pub(crate) fn div_impl(dividend: &Decimal, divisor: &Decimal) -> CalculationResult { unreachable!() 






























































































































}

struct DivResult {
    quotient: Buf12,
    scale: i32,
    require_unscale: bool,
}

// Remainder processing loop for the 32-bit divisor path.
// Kept out-of-line to reduce code size of div_impl's fast path.
#[inline(never)]
fn div_remainder_32(
    mut remainder: u32,
    divisor32: u32,
    mut quotient: Buf12,
    mut scale: i32,
) -> Result<DivResult, DivError> { unreachable!() 












































































}

// Remainder processing loop for the 64-bit divisor path.
fn div_remainder_64(
    mut remainder: Buf16,
    divisor64: u64,
    mut quotient: Buf12,
    mut scale: i32,
) -> Result<DivResult, DivError> { unreachable!() 













































































}

// Remainder processing loop for the 96-bit divisor path.
fn div_remainder_96(
    mut remainder: Buf16,
    divisor: Buf12,
    mut quotient: Buf12,
    mut scale: i32,
) -> Result<DivResult, DivError> { unreachable!() 






























































































}

// Multiply num by power (multiple of 10). Power must be 32 bits.
// Returns the overflow, if any
fn increase_scale(num: &mut Buf12, power: u64) -> u32 { unreachable!() 









}

// Multiply num by power (multiple of 10). Power must be 32 bits.
fn increase_scale64(num: &mut Buf16, power: u64) { unreachable!() 





}

// Adjust the number to deal with an overflow. This function follows being scaled up (i.e. multiplied
// by 10, so this effectively tries to reverse that by dividing by 10 then feeding in the high bit
// to undo the overflow and rounding instead.
// Returns the updated scale.
#[inline]
fn unscale_from_overflow(num: &mut Buf12, scale: i32, sticky: bool) -> Result<i32, DivError> { unreachable!() 



























}

#[inline]
fn round_up(num: &mut Buf12, scale: i32) -> Result<i32, DivError> { unreachable!() 











}

fn unscale(num: &mut Buf12, scale: i32) -> i32 { unreachable!() 



















}
