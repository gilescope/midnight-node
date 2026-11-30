//! Simple stack-allocated vector.

#![cfg(not(feature = "alloc"))]
#![doc(hidden)]

use crate::bigint;
use core::{cmp, mem, ops, ptr, slice};

/// Simple stack vector implementation.
#[derive(Clone)]
pub struct StackVec {
    /// The raw buffer for the elements.
    data: [mem::MaybeUninit<bigint::Limb>; bigint::BIGINT_LIMBS],
    /// The number of elements in the array (we never need more than u16::MAX).
    length: u16,
}

#[allow(clippy::new_without_default)]
impl StackVec {
    /// Construct an empty vector.
    #[inline]
    pub const fn new() -> Self {
        Self {
            length: 0,
            data: [mem::MaybeUninit::uninit(); bigint::BIGINT_LIMBS],
        }
    }

    /// Construct a vector from an existing slice.
    #[inline]
    pub fn try_from(x: &[bigint::Limb]) -> Option<Self> { unreachable!() 



}

    /// Sets the length of a vector.
    ///
    /// This will explicitly set the size of the vector, without actually
    /// modifying its buffers, so it is up to the caller to ensure that the
    /// vector is actually the specified size.
    ///
    /// # Safety
    ///
    /// Safe as long as `len` is less than `BIGINT_LIMBS`.
    #[inline]
    pub unsafe fn set_len(&mut self, len: usize) { unreachable!() 




}

    /// The number of elements stored in the vector.
    #[inline]
    pub const fn len(&self) -> usize {
        self.length as usize
    }

    /// If the vector is empty.
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The number of items the vector can hold.
    #[inline]
    pub const fn capacity(&self) -> usize {
        bigint::BIGINT_LIMBS as usize
    }

    /// Append an item to the vector, without bounds checking.
    ///
    /// # Safety
    ///
    /// Safe if `self.len() < self.capacity()`.
    #[inline]
    pub unsafe fn push_unchecked(&mut self, value: bigint::Limb) { unreachable!() 






}

    /// Append an item to the vector.
    #[inline]
    pub fn try_push(&mut self, value: bigint::Limb) -> Option<()> { unreachable!() 







}

    /// Remove an item from the end of a vector, without bounds checking.
    ///
    /// # Safety
    ///
    /// Safe if `self.len() > 0`.
    #[inline]
    pub unsafe fn pop_unchecked(&mut self) -> bigint::Limb { unreachable!() 





}

    /// Remove an item from the end of the vector and return it, or None if empty.
    #[inline]
    pub fn pop(&mut self) -> Option<bigint::Limb> { unreachable!() 






}

    /// Add items from a slice to the vector, without bounds checking.
    ///
    /// # Safety
    ///
    /// Safe if `self.len() + slc.len() <= self.capacity()`.
    #[inline]
    pub unsafe fn extend_unchecked(&mut self, slc: &[bigint::Limb]) { unreachable!() 










}

    /// Copy elements from a slice and append them to the vector.
    #[inline]
    pub fn try_extend(&mut self, slc: &[bigint::Limb]) -> Option<()> { unreachable!() 







}

    /// Truncate vector to new length, dropping any items after `len`.
    ///
    /// # Safety
    ///
    /// Safe as long as `len <= self.capacity()`.
    unsafe fn truncate_unchecked(&mut self, len: usize) { unreachable!() 


}

    /// Resize the buffer, without bounds checking.
    ///
    /// # Safety
    ///
    /// Safe as long as `len <= self.capacity()`.
    #[inline]
    pub unsafe fn resize_unchecked(&mut self, len: usize, value: bigint::Limb) { unreachable!() 




















}

    /// Try to resize the buffer.
    ///
    /// If the new length is smaller than the current length, truncate
    /// the input. If it's larger, then append elements to the buffer.
    #[inline]
    pub fn try_resize(&mut self, len: usize, value: bigint::Limb) -> Option<()> { unreachable!() 







}

    // HI

    /// Get the high 64 bits from the vector.
    #[inline(always)]
    pub fn hi64(&self) -> (u64, bool) {
        bigint::hi64(self)
    }

    // FROM

    /// Create StackVec from u64 value.
    #[inline(always)]
    pub fn from_u64(x: u64) -> Self {
        bigint::from_u64(x)
    }

    // MATH

    /// Normalize the integer, so any leading zero values are removed.
    #[inline]
    pub fn normalize(&mut self) { unreachable!() 

}

    /// Get if the big integer is normalized.
    #[inline]
    pub fn is_normalized(&self) -> bool { unreachable!() 

}

    /// AddAssign small integer.
    #[inline]
    pub fn add_small(&mut self, y: bigint::Limb) -> Option<()> { unreachable!() 

}

    /// MulAssign small integer.
    #[inline]
    pub fn mul_small(&mut self, y: bigint::Limb) -> Option<()> { unreachable!() 

}
}

impl PartialEq for StackVec {
    #[inline]
    #[allow(clippy::op_ref)]
    fn eq(&self, other: &Self) -> bool { unreachable!() 


}
}

impl Eq for StackVec {
}

impl cmp::PartialOrd for StackVec {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> { unreachable!() 

}
}

impl cmp::Ord for StackVec {
    #[inline]
    fn cmp(&self, other: &Self) -> cmp::Ordering { unreachable!() 

}
}

impl ops::Deref for StackVec {
    type Target = [bigint::Limb];
    #[inline]
    fn deref(&self) -> &[bigint::Limb] { unreachable!() 






}
}

impl ops::DerefMut for StackVec {
    #[inline]
    fn deref_mut(&mut self) -> &mut [bigint::Limb] { unreachable!() 






}
}

impl ops::MulAssign<&[bigint::Limb]> for StackVec {
    #[inline]
    fn mul_assign(&mut self, rhs: &[bigint::Limb]) { unreachable!() 

}
}
