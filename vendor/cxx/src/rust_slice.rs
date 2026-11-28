#![allow(missing_docs)]

use core::mem::{self, MaybeUninit};
use core::ptr::{self, NonNull};
use core::slice;

// ABI compatible with C++ rust::Slice<T> (not necessarily &[T]).
#[repr(C)]
pub struct RustSlice {
    repr: [MaybeUninit<usize>; mem::size_of::<NonNull<[()]>>() / mem::size_of::<usize>()],
}

impl RustSlice {
    pub fn from_ref<T>(slice: &[T]) -> Self { unreachable!() 



}

    pub fn from_mut<T>(slice: &mut [T]) -> Self { unreachable!() 



}

    pub unsafe fn as_slice<'a, T>(self) -> &'a [T] { unreachable!() 



}

    pub unsafe fn as_mut_slice<'a, T>(self) -> &'a mut [T] { unreachable!() 



}

    pub(crate) fn from_raw_parts<T>(ptr: NonNull<T>, len: usize) -> Self { unreachable!() 





}

    pub(crate) fn as_non_null_ptr<T>(&self) -> NonNull<T> { unreachable!() 



}

    pub(crate) fn len(&self) -> usize { unreachable!() 






}
}

const_assert_eq!(mem::size_of::<NonNull<[()]>>(), mem::size_of::<RustSlice>());
const_assert_eq!(
    mem::align_of::<NonNull<[()]>>(),
    mem::align_of::<RustSlice>(),
);
