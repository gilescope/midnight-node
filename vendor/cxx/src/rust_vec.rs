#![cfg(feature = "alloc")]
#![allow(missing_docs)]

use alloc::vec::Vec;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{self, MaybeUninit};
use core::ptr;

// ABI compatible with C++ rust::Vec<T> (not necessarily alloc::vec::Vec<T>).
#[repr(C)]
pub struct RustVec<T> {
    repr: [MaybeUninit<usize>; mem::size_of::<Vec<c_void>>() / mem::size_of::<usize>()],
    marker: PhantomData<Vec<T>>,
}

impl<T> RustVec<T> {
    pub fn new() -> Self { unreachable!() 

}

    pub fn from(v: Vec<T>) -> Self { unreachable!() 

}

    pub fn from_ref(v: &Vec<T>) -> &Self { unreachable!() 

}

    pub fn from_mut(v: &mut Vec<T>) -> &mut Self { unreachable!() 

}

    pub fn into_vec(self) -> Vec<T> { unreachable!() 

}

    pub fn as_vec(&self) -> &Vec<T> { unreachable!() 

}

    pub fn as_mut_vec(&mut self) -> &mut Vec<T> { unreachable!() 

}

    pub fn len(&self) -> usize { unreachable!() 

}

    pub fn capacity(&self) -> usize { unreachable!() 

}

    pub fn as_ptr(&self) -> *const T { unreachable!() 

}

    pub fn reserve_total(&mut self, new_cap: usize) { unreachable!() 





}

    pub unsafe fn set_len(&mut self, len: usize) { unreachable!() 

}

    pub fn truncate(&mut self, len: usize) { unreachable!() 

}
}

impl<T> Drop for RustVec<T> {
    fn drop(&mut self) { unreachable!() 

}
}
