mod builder;

pub use builder::ByteBuilder;
use std::marker::PhantomData;

/// A typed slice of bytes
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteSlice<'a, T> {
    slice: &'a [u8],
    phantom: PhantomData<T>,
}

/// A typed Array of bytes
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ByteArray<T: ?Sized> {
    array: Box<[u8]>,
    phantom: PhantomData<T>,
}

impl<T> AsRef<[u8]> for ByteArray<T> {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl<'a, T> AsRef<[u8]> for ByteSlice<'a, T> {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl<T> ByteArray<T> {
    pub fn as_byteslice(&self) -> ByteSlice<'_, T> { unreachable!() 




}
    pub fn as_slice(&self) -> &[u8] { unreachable!() 

}

    fn from_vec(v: Vec<u8>) -> Self { unreachable!() 




}
}

impl<T> From<Vec<u8>> for ByteArray<T> {
    fn from(v: Vec<u8>) -> Self { unreachable!() 

}
}

impl<'a, T> ByteSlice<'a, T> {
    pub fn as_slice(&self) -> &[u8] { unreachable!() 

}

    fn sub_byteslice<U>(&'a self, start: usize, size: usize) -> ByteSlice<'a, U> { unreachable!() 




}
}

pub trait ByteAccessor<A> {
    const START_SIZE: (usize, usize);
}

impl<T> ByteArray<T> {
    pub fn sub<U>(&self) -> ByteSlice<'_, U>
    where
        T: ByteAccessor<U>,
    { unreachable!() 





}
}

impl<'a, T> ByteSlice<'a, T> {
    pub fn sub<U>(&'a self) -> ByteSlice<'a, U>
    where
        T: ByteAccessor<U>,
    { unreachable!() 


}
}

#[cfg(test)]
mod tests {
    use super::*;

    pub struct Big;
    pub struct Little;

    impl ByteAccessor<Little> for Big {
        const START_SIZE: (usize, usize) = (2, 3);
    }

    #[test]
    pub fn typed_accessor() {
        let v: Vec<u8> = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let b: ByteArray<Big> = v.into();
        assert_eq!(b.sub::<Little>().as_slice(), [2, 3, 4])
    }
}
