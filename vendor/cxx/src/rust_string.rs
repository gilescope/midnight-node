#![cfg(feature = "alloc")]
#![allow(missing_docs)]

use alloc::string::String;
use core::mem::{self, MaybeUninit};
use core::ptr;

// ABI compatible with C++ rust::String (not necessarily alloc::string::String).
#[repr(C)]
pub struct RustString {
    repr: [MaybeUninit<usize>; mem::size_of::<String>() / mem::size_of::<usize>()],
}

impl RustString {
    pub fn from(s: String) -> Self { unreachable!() 

}

    pub fn from_ref(s: &String) -> &Self { unreachable!() 

}

    pub fn from_mut(s: &mut String) -> &mut Self { unreachable!() 

}

    pub fn into_string(self) -> String { unreachable!() 

}

    pub fn as_string(&self) -> &String { unreachable!() 

}

    pub fn as_mut_string(&mut self) -> &mut String { unreachable!() 

}
}

impl Drop for RustString {
    fn drop(&mut self) { unreachable!() 

}
}

const_assert_eq!(mem::size_of::<[usize; 3]>(), mem::size_of::<RustString>());
const_assert_eq!(mem::size_of::<String>(), mem::size_of::<RustString>());
const_assert_eq!(mem::align_of::<String>(), mem::align_of::<RustString>());
