//! ASN.1 `SEQUENCE OF` support.

use crate::{
    DerOrd, Encode, EncodeValue, Error, FixedTag, Length, Tag, ValueOrd, Writer, ord::iter_cmp,
};
use core::cmp::Ordering;

#[cfg(any(feature = "alloc", feature = "heapless"))]
use crate::{Decode, DecodeValue, Header, Reader};
#[cfg(feature = "alloc")]
use alloc::vec::Vec;
#[cfg(feature = "heapless")]
use {crate::ErrorKind, core::slice};

/// ASN.1 `SEQUENCE OF` backed by an array.
///
/// This type implements an append-only `SEQUENCE OF` type which is stack-based
/// and does not depend on `alloc` support.
// TODO(tarcieri): use `ArrayVec` when/if it's merged into `core` (rust-lang/rfcs#3316)
#[cfg(feature = "heapless")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SequenceOf<T, const N: usize> {
    inner: heapless::Vec<T, N>,
}

#[cfg(feature = "heapless")]
impl<T, const N: usize> SequenceOf<T, N> {
    /// Create a new [`SequenceOf`].
    #[must_use]
    pub fn new() -> Self { unreachable!() 



}

    /// Add an element to this [`SequenceOf`].
    ///
    /// # Errors
    /// If this sequence is overlength.
    pub fn add(&mut self, element: T) -> Result<(), Error> { unreachable!() 



}

    /// Borrow the elements of this [`SequenceOf`] as a slice.
    pub fn as_slice(&self) -> &[T] { unreachable!() 

}

    /// Borrow the elements of this [`SequenceOf`] mutably as a slice.
    pub fn as_mut_slice(&mut self) -> &mut [T] { unreachable!() 

}

    /// Get an element of this [`SequenceOf`].
    pub fn get(&self, index: usize) -> Option<&T> { unreachable!() 

}

    /// Extract the inner `heapless::Vec`.
    pub fn into_inner(self) -> heapless::Vec<T, N> { unreachable!() 

}

    /// Iterate over the elements in this [`SequenceOf`].
    pub fn iter(&self) -> SequenceOfIter<'_, T> { unreachable!() 



}

    /// Is this [`SequenceOf`] empty?
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// Number of elements in this [`SequenceOf`].
    pub fn len(&self) -> usize { unreachable!() 

}
}

#[cfg(feature = "heapless")]
impl<T, const N: usize> AsRef<[T]> for SequenceOf<T, N> {
    fn as_ref(&self) -> &[T] { unreachable!() 

}
}

#[cfg(feature = "heapless")]
impl<T, const N: usize> AsMut<[T]> for SequenceOf<T, N> {
    fn as_mut(&mut self) -> &mut [T] { unreachable!() 

}
}

#[cfg(feature = "heapless")]
impl<T, const N: usize> Default for SequenceOf<T, N> {
    fn default() -> Self { unreachable!() 

}
}

#[cfg(feature = "heapless")]
impl<'a, T, const N: usize> DecodeValue<'a> for SequenceOf<T, N>
where
    T: Decode<'a>,
{
    type Error = T::Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, _header: Header) -> Result<Self, Self::Error> { unreachable!() 







}
}

#[cfg(feature = "heapless")]
impl<T, const N: usize> EncodeValue for SequenceOf<T, N>
where
    T: Encode,
{
    fn value_len(&self) -> Result<Length, Error> { unreachable!() 


}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 





}
}

#[cfg(feature = "heapless")]
impl<T, const N: usize> FixedTag for SequenceOf<T, N> {
    const TAG: Tag = Tag::Sequence;
}

#[cfg(feature = "heapless")]
impl<T, const N: usize> ValueOrd for SequenceOf<T, N>
where
    T: DerOrd,
{
    fn value_cmp(&self, other: &Self) -> Result<Ordering, Error> { unreachable!() 

}
}

/// Iterator over the elements of an [`SequenceOf`].
#[cfg(feature = "heapless")]
#[derive(Clone, Debug)]
pub struct SequenceOfIter<'a, T> {
    /// Inner iterator.
    inner: slice::Iter<'a, T>,
}

#[cfg(feature = "heapless")]
impl<'a, T: 'a> Iterator for SequenceOfIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> { unreachable!() 

}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

#[cfg(feature = "heapless")]
impl<'a, T: 'a> ExactSizeIterator for SequenceOfIter<'a, T> {}

impl<T: Encode> EncodeValue for [T] {
    fn value_len(&self) -> Result<Length, Error> { unreachable!() 


}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 





}
}

#[cfg(feature = "heapless")]
impl<'a, T, const N: usize> DecodeValue<'a> for [T; N]
where
    T: Decode<'a>,
{
    type Error = T::Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self, Self::Error> { unreachable!() 





}
}

impl<T, const N: usize> EncodeValue for [T; N]
where
    T: Encode,
{
    fn value_len(&self) -> Result<Length, Error> { unreachable!() 


}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 

}
}

impl<T, const N: usize> FixedTag for [T; N] {
    const TAG: Tag = Tag::Sequence;
}

impl<T, const N: usize> ValueOrd for [T; N]
where
    T: DerOrd,
{
    fn value_cmp(&self, other: &Self) -> Result<Ordering, Error> { unreachable!() 

}
}

#[cfg(feature = "alloc")]
impl<'a, T> DecodeValue<'a> for Vec<T>
where
    T: Decode<'a>,
{
    type Error = T::Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, _header: Header) -> Result<Self, Self::Error> { unreachable!() 







}
}

#[cfg(feature = "alloc")]
impl<T> EncodeValue for Vec<T>
where
    T: Encode,
{
    fn value_len(&self) -> Result<Length, Error> { unreachable!() 


}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 

}
}

#[cfg(feature = "alloc")]
impl<T> FixedTag for Vec<T> {
    const TAG: Tag = Tag::Sequence;
}

#[cfg(feature = "alloc")]
impl<T> ValueOrd for Vec<T>
where
    T: DerOrd,
{
    fn value_cmp(&self, other: &Self) -> Result<Ordering, Error> { unreachable!() 

}
}

#[cfg(all(test, feature = "heapless"))]
mod tests {
    use super::SequenceOf;
    use crate::{Decode, DerOrd, ErrorKind, Length};
    use hex_literal::hex;

    #[test]
    fn sequenceof_valueord_value_cmp() {
        use core::cmp::Ordering;

        let arr1 = {
            let mut arr: SequenceOf<u16, 2> = SequenceOf::new();
            arr.add(0u16).expect("element to be added");
            arr.add(2u16).expect("element to be added");
            arr
        };
        let arr2 = {
            let mut arr: SequenceOf<u16, 2> = SequenceOf::new();
            arr.add(0u16).expect("element to be added");
            arr.add(1u16).expect("element to be added");
            arr
        };
        assert_eq!(arr1.der_cmp(&arr2), Ok(Ordering::Greater));
    }

    #[test]
    fn sequenceof_data_too_short() {
        let invalid_data = &hex!(
            "30 02" // SEQUENCE tag and length (shorter than actual data)
                "02 01" // INTEGER tag and length
                    "05"
        );
        let err = SequenceOf::<u16, 5>::from_der(invalid_data)
            .expect_err("read_nested should narrow down the data slice");
        assert_eq!(
            ErrorKind::Incomplete {
                expected_len: Length::new(5),
                actual_len: Length::new(4)
            },
            err.kind()
        );
    }
}
