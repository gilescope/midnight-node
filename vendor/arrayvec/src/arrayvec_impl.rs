use std::ptr;
use std::slice;

use crate::CapacityError;

/// Implements basic arrayvec methods - based on a few required methods
/// for length and element access.
pub(crate) trait ArrayVecImpl {
    type Item;
    const CAPACITY: usize;

    fn len(&self) -> usize;

    unsafe fn set_len(&mut self, new_len: usize);

    /// Return a slice containing all elements of the vector.
    fn as_slice(&self) -> &[Self::Item] { unreachable!() 




}

    /// Return a mutable slice containing all elements of the vector.
    fn as_mut_slice(&mut self) -> &mut [Self::Item] { unreachable!() 




}

    /// Return a raw pointer to the vector's buffer.
    fn as_ptr(&self) -> *const Self::Item;

    /// Return a raw mutable pointer to the vector's buffer.
    fn as_mut_ptr(&mut self) -> *mut Self::Item;

    #[track_caller]
    fn push(&mut self, element: Self::Item) { unreachable!() 

}

    fn try_push(&mut self, element: Self::Item) -> Result<(), CapacityError<Self::Item>> { unreachable!() 








}

    unsafe fn push_unchecked(&mut self, element: Self::Item) { unreachable!() 




}

    fn pop(&mut self) -> Option<Self::Item> { unreachable!() 








}

    fn clear(&mut self) { unreachable!() 

}

    fn truncate(&mut self, new_len: usize) { unreachable!() 








}
}

