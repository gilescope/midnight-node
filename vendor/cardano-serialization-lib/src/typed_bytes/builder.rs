use crate::typed_bytes::ByteArray;
use std::marker::PhantomData;
use std::num::NonZeroUsize;

/// A dynamically created buffer for T
#[derive(Clone)]
pub struct ByteBuilder<T> {
    buffer: Vec<u8>,
    phantom: PhantomData<T>,
    expected: Option<NonZeroUsize>,
}

impl<T> From<ByteBuilder<T>> for Vec<u8> {
    fn from(bb: ByteBuilder<T>) -> Vec<u8> { unreachable!() 

}
}

impl<T> ByteBuilder<T> {
    /// Create an unconstrained Builder
    pub fn new() -> Self { unreachable!() 





}

    /// Create a builder of fixed size
    pub fn new_fixed(size: NonZeroUsize) -> Self { unreachable!() 





}

    /// Append an u8 in the builder
    pub fn u8(self, v: u8) -> Self { unreachable!() 







}
    /// Append bytes in the builder
    pub fn bytes(self, v: &[u8]) -> Self { unreachable!() 







}

    /// fold over an iterator
    pub fn fold<F, I>(self, l: I, f: F) -> Self
    where
        I: Iterator,
        F: FnMut(Self, I::Item) -> Self,
    { unreachable!() 

}

    /// write an iterator of maximum 256 items using the closure F
    ///
    /// note that the buffer contains a byte to represent the size
    /// of the list
    pub fn iter8<F, I>(self, l: I, f: F) -> Self
    where
        I: Iterator + ExactSizeIterator,
        F: FnMut(Self, I::Item) -> Self,
    { unreachable!() 



}

    /// write an iterator of maximum 2^16 items using the closure F
    ///
    /// note that the buffer contains 2 bytes to represent the size
    /// of the list
    pub fn iter16<F, I>(self, l: I, f: F) -> Self
    where
        I: Iterator + ExactSizeIterator,
        F: FnMut(Self, I::Item) -> Self,
    { unreachable!() 



}

    pub fn sub<F, U>(self, f: F) -> Self
    where
        F: Fn(ByteBuilder<U>) -> ByteBuilder<U>,
    { unreachable!() 










}

    /// Append an u16 in the builder
    pub fn u16(self, v: u16) -> Self { unreachable!() 

}

    /// Append an u32 in the builder
    pub fn u32(self, v: u32) -> Self { unreachable!() 

}

    /// Append an u64 in the builder
    pub fn u64(self, v: u64) -> Self { unreachable!() 

}

    /// Append an u128 in the builder
    pub fn u128(self, v: u128) -> Self { unreachable!() 

}

    /// Finalize the buffer and return a fixed ByteArray of T
    pub fn finalize(self) -> ByteArray<T> { unreachable!() 














}

    /// Finalize the buffer and return a fixed ByteArray of T
    pub fn finalize_as_vec(self) -> Vec<u8> { unreachable!() 

}
}
