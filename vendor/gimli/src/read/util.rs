#[cfg(feature = "read")]
use alloc::boxed::Box;
#[cfg(feature = "read")]
use alloc::vec::Vec;
use core::fmt;
use core::mem::MaybeUninit;
use core::ops;
use core::ptr;
use core::slice;

mod sealed {
    /// # Safety
    /// Implementer must not modify the content in storage.
    pub unsafe trait Sealed {
        type Storage;

        fn new_storage() -> Self::Storage;

        fn grow(_storage: &mut Self::Storage, _additional: usize) -> Result<(), CapacityFull> { unreachable!() 

}
    }

    #[derive(Clone, Copy, Debug)]
    pub struct CapacityFull;
}

use sealed::*;

/// Marker trait for types that can be used as backing storage when a growable array type is needed.
///
/// This trait is sealed and cannot be implemented for types outside this crate.
pub trait ArrayLike: Sealed {
    /// Type of the elements being stored.
    type Item;

    #[doc(hidden)]
    fn as_slice(storage: &Self::Storage) -> &[MaybeUninit<Self::Item>];

    #[doc(hidden)]
    fn as_mut_slice(storage: &mut Self::Storage) -> &mut [MaybeUninit<Self::Item>];
}

// SAFETY: does not modify the content in storage.
unsafe impl<T, const N: usize> Sealed for [T; N] {
    type Storage = [MaybeUninit<T>; N];

    fn new_storage() -> Self::Storage { unreachable!() 


}
}

impl<T, const N: usize> ArrayLike for [T; N] {
    type Item = T;

    fn as_slice(storage: &Self::Storage) -> &[MaybeUninit<T>] { unreachable!() 

}

    fn as_mut_slice(storage: &mut Self::Storage) -> &mut [MaybeUninit<T>] { unreachable!() 

}
}

// SAFETY: does not modify the content in storage.
#[cfg(feature = "read")]
unsafe impl<T, const N: usize> Sealed for Box<[T; N]> {
    type Storage = Box<[MaybeUninit<T>; N]>;

    fn new_storage() -> Self::Storage { unreachable!() 


}
}

#[cfg(feature = "read")]
impl<T, const N: usize> ArrayLike for Box<[T; N]> {
    type Item = T;

    fn as_slice(storage: &Self::Storage) -> &[MaybeUninit<T>] { unreachable!() 

}

    fn as_mut_slice(storage: &mut Self::Storage) -> &mut [MaybeUninit<T>] { unreachable!() 

}
}

#[cfg(feature = "read")]
unsafe impl<T> Sealed for Vec<T> {
    type Storage = Box<[MaybeUninit<T>]>;

    fn new_storage() -> Self::Storage { unreachable!() 

}

    fn grow(storage: &mut Self::Storage, additional: usize) -> Result<(), CapacityFull> { unreachable!() 






}
}

#[cfg(feature = "read")]
impl<T> ArrayLike for Vec<T> {
    type Item = T;

    fn as_slice(storage: &Self::Storage) -> &[MaybeUninit<T>] { unreachable!() 

}

    fn as_mut_slice(storage: &mut Self::Storage) -> &mut [MaybeUninit<T>] { unreachable!() 

}
}

pub(crate) struct ArrayVec<A: ArrayLike> {
    storage: A::Storage,
    len: usize,
}

impl<A: ArrayLike> ArrayVec<A> {
    pub fn new() -> Self { unreachable!() 




}

    pub fn clear(&mut self) { unreachable!() 





}

    pub fn try_push(&mut self, value: A::Item) -> Result<(), CapacityFull> { unreachable!() 









}

    pub fn try_insert(&mut self, index: usize, element: A::Item) -> Result<(), CapacityFull> { unreachable!() 
















}

    pub fn pop(&mut self) -> Option<A::Item> { unreachable!() 







}

    pub fn swap_remove(&mut self, index: usize) -> A::Item { unreachable!() 



}
}

#[cfg(feature = "read")]
impl<T> ArrayVec<Vec<T>> {
    pub fn into_vec(mut self) -> Vec<T> { unreachable!() 






}
}

impl<A: ArrayLike> Drop for ArrayVec<A> {
    fn drop(&mut self) { unreachable!() 

}
}

impl<A: ArrayLike> Default for ArrayVec<A> {
    fn default() -> Self { unreachable!() 

}
}

impl<A: ArrayLike> ops::Deref for ArrayVec<A> {
    type Target = [A::Item];

    fn deref(&self) -> &[A::Item] { unreachable!() 




}
}

impl<A: ArrayLike> ops::DerefMut for ArrayVec<A> {
    fn deref_mut(&mut self) -> &mut [A::Item] { unreachable!() 




}
}

impl<A: ArrayLike> Clone for ArrayVec<A>
where
    A::Item: Clone,
{
    fn clone(&self) -> Self { unreachable!() 





}
}

impl<A: ArrayLike> PartialEq for ArrayVec<A>
where
    A::Item: PartialEq,
{
    fn eq(&self, other: &Self) -> bool { unreachable!() 

}
}

impl<A: ArrayLike> Eq for ArrayVec<A> where A::Item: Eq {}

impl<A: ArrayLike> fmt::Debug for ArrayVec<A>
where
    A::Item: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}
