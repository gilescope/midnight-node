//! Constant time operations
//!
//! This module exports traits to do basic checking operation in constant time,
//! those operations are:
//!
//! * CtZero : constant time zero and non-zero checking
//! * CtEqual : constant time equality and non-equality checking
//! * CtLesser : constant time less (<) and opposite greater-equal (>=) checking
//! * CtGreater : constant time greater (>) and opposite lesser-equal (<=) checking
//!
//! And simple types to manipulate those capabilities in a safer way:
//!
//! * Choice : Constant time boolean and safe methods.
//!            this was initially called CtBool but aligned to other implementation.
//! * CtOption : Constant time Option type.
//!
//! Great care has been done to make operation constant so that it's useful in
//! cryptographic context, but we're not protected from implementation bug,
//! compiler optimisations, gamma rays and other Moon-Mars alignments.
//!
//! The general functionality would be a great addition to the rust core library
//! to have those type of things built-in and crucially more eyeballs.

/// Constant time boolean
///
/// This implementation uses a u64 under the hood, but it's never exposed
/// and only used through abstraction that push toward more constant time
/// operations.
///
/// Choice can be combined with simple And operation.
///
/// Choice can be converted back to a boolean operations, although
/// once this is done, the operation will likely be non-constant.
#[derive(Clone, Copy)]
pub struct Choice(pub(crate) u64);

/// Constant time equivalent to Option.
///
/// The T type is always present in the data structure,
/// it's just marked as valid / invalid with a Choice
/// type.
#[derive(Clone)]
pub struct CtOption<T> {
    present: Choice, // if present the value is there and valid
    t: T,
}

impl Choice {
    pub fn is_true(self) -> bool {
        self.0 == 1
    }
    pub fn is_false(self) -> bool { unreachable!() 

}
    pub fn negate(self) -> Self {
        Choice(1 ^ self.0)
    }
}

impl From<Choice> for bool {
    fn from(c: Choice) -> bool {
        c.is_true()
    }
}

impl core::ops::BitAnd for Choice {
    type Output = Choice;
    fn bitand(self, b: Choice) -> Choice { unreachable!() 

}
}

impl core::ops::BitOr for Choice {
    type Output = Choice;
    fn bitor(self, b: Choice) -> Choice { unreachable!() 

}
}

impl core::ops::BitXor for Choice {
    type Output = Choice;
    fn bitxor(self, b: Choice) -> Choice { unreachable!() 

}
}

impl<T> From<(Choice, T)> for CtOption<T> {
    fn from(c: (Choice, T)) -> CtOption<T> { unreachable!() 




}
}

impl<T> CtOption<T> {
    pub fn into_option(self) -> Option<T> { unreachable!() 





}
}

/// Check in constant time if the object is zero or non-zero
///
/// Note that zero means 0 with integer primitive, or for array of integer
/// it means all elements are 0
pub trait CtZero {
    fn ct_zero(self) -> Choice;
    fn ct_nonzero(self) -> Choice;
}

/// Check in constant time if the left object is greater than right object
///
/// This equivalent to the > operator found in the core library.
pub trait CtGreater: Sized {
    fn ct_gt(a: Self, b: Self) -> Choice;
    fn ct_le(a: Self, b: Self) -> Choice { unreachable!() 

}
}

/// Check in constant time if the left object is lesser than right object
///
/// This equivalent to the < operator found in the core library.
pub trait CtLesser: Sized {
    fn ct_lt(a: Self, b: Self) -> Choice;
    fn ct_ge(a: Self, b: Self) -> Choice { unreachable!() 

}
}

/// Check in constant time if the left object is equal to the right object
///
/// This equivalent to the == operator found in the core library.
pub trait CtEqual<Rhs: ?Sized = Self> {
    fn ct_eq(self, b: Rhs) -> Choice;
    fn ct_ne(self, b: Rhs) -> Choice;
}

impl CtZero for u64 {
    fn ct_zero(self) -> Choice {
        Choice(1 ^ ((self | self.wrapping_neg()) >> 63))
    }
    fn ct_nonzero(self) -> Choice {
        Choice((self | self.wrapping_neg()) >> 63)
    }
}

impl CtEqual for u64 {
    fn ct_eq(self, b: Self) -> Choice {
        Self::ct_zero(self ^ b)
    }
    fn ct_ne(self, b: Self) -> Choice { unreachable!() 

}
}

impl CtZero for u8 {
    fn ct_zero(self) -> Choice { unreachable!() 

}
    fn ct_nonzero(self) -> Choice {
        (self as u64).ct_nonzero()
    }
}

impl CtEqual for u8 {
    fn ct_eq(self, b: Self) -> Choice {
        (self as u64).ct_eq(b as u64)
    }
    fn ct_ne(self, b: Self) -> Choice { unreachable!() 

}
}

impl CtLesser for u64 {
    fn ct_lt(a: Self, b: Self) -> Choice { unreachable!() 

}
}

impl CtGreater for u64 {
    fn ct_gt(a: Self, b: Self) -> Choice { unreachable!() 

}
}

impl<const N: usize> CtZero for &[u8; N] {
    fn ct_zero(self) -> Choice { unreachable!() 





}
    fn ct_nonzero(self) -> Choice { unreachable!() 





}
}

impl<const N: usize> CtZero for &[u64; N] {
    fn ct_zero(self) -> Choice { unreachable!() 





}
    fn ct_nonzero(self) -> Choice { unreachable!() 





}
}

impl CtZero for &[u64] {
    fn ct_zero(self) -> Choice { unreachable!() 





}
    fn ct_nonzero(self) -> Choice { unreachable!() 





}
}

impl<const N: usize> CtEqual for &[u8; N] {
    fn ct_eq(self, b: Self) -> Choice {
        let mut acc = 0u64;
        for (x, y) in self.iter().zip(b.iter()) {
            acc |= (*x as u64) ^ (*y as u64);
        }
        acc.ct_zero()
    }
    fn ct_ne(self, b: Self) -> Choice {
        self.ct_eq(b).negate()
    }
}
impl<const N: usize> CtEqual for &[u64; N] {
    fn ct_eq(self, b: Self) -> Choice { unreachable!() 





}
    fn ct_ne(self, b: Self) -> Choice { unreachable!() 

}
}

impl CtEqual for &[u8] {
    fn ct_eq(self, b: &[u8]) -> Choice { unreachable!() 






}
    fn ct_ne(self, b: Self) -> Choice { unreachable!() 

}
}

impl CtEqual for &[u64] {
    fn ct_eq(self, b: Self) -> Choice { unreachable!() 






}
    fn ct_ne(self, b: Self) -> Choice { unreachable!() 

}
}

// big endian representation of a number, but also leading byte of a array being the MSB.
impl<const N: usize> CtLesser for &[u8; N] {
    fn ct_lt(a: Self, b: Self) -> Choice { unreachable!() 








}
}

#[allow(unused)]
pub(crate) fn ct_array64_maybe_swap_with<const N: usize>(
    a: &mut [u64; N],
    b: &mut [u64; N],
    swap: Choice,
) { unreachable!() 











}

#[allow(unused)]
pub(crate) fn ct_array32_maybe_swap_with<const N: usize>(
    a: &mut [i32; N],
    b: &mut [i32; N],
    swap: Choice,
) { unreachable!() 











}

#[allow(unused)]
pub(crate) fn ct_array64_maybe_set<const N: usize>(a: &mut [u64; N], b: &[u64; N], swap: Choice) {
    let mut tmp = [0; N];
    let mask = swap.0.wrapping_neg(); // 0 | -1
    for (xo, (xa, xb)) in tmp.iter_mut().zip(a.iter().zip(b.iter())) {
        *xo = (*xa ^ *xb) & mask; // 0 if mask is 0 or xa^xb
    }
    for (xa, xo) in a.iter_mut().zip(tmp.iter()) {
        *xa ^= xo;
    }
}

#[allow(unused)]
pub(crate) fn ct_array32_maybe_set<const N: usize>(a: &mut [i32; N], b: &[i32; N], swap: Choice) { unreachable!() 








}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ct_zero() {
        assert!(0u64.ct_zero().is_true());
        assert!(1u64.ct_zero().is_false());
        assert!(2u64.ct_zero().is_false());
        assert!(0xffffu64.ct_zero().is_false());

        assert!((&[0u8, 0, 0]).ct_zero().is_true());
        assert!((&[0u64, 0, 1]).ct_zero().is_false());
        assert!((&[0u8, 1, 0]).ct_zero().is_false());
        assert!((&[0xffffffu64, 0x00, 0x00]).ct_zero().is_false());
    }

    #[test]
    fn ct_nonzero() {
        assert!(0u64.ct_nonzero().is_false());
        assert!(1u64.ct_nonzero().is_true());
        assert!(2u64.ct_nonzero().is_true());
        assert!(0xffffu64.ct_nonzero().is_true());
    }

    #[test]
    fn test_ct_less() {
        assert!(u64::ct_lt(10, 20).is_true());
        assert!(u64::ct_gt(10, 20).is_false());
        let a: [u8; 4] = [0u8, 1, 2, 3];
        assert_eq!(<&[u8; 4]>::ct_lt(&a, &[1, 1, 2, 3]).is_true(), true);
    }
}
