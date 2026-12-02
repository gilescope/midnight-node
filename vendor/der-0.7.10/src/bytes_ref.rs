//! Common handling for types backed by byte slices with enforcement of a
//! library-level length limitation i.e. `Length::max()`.

use crate::{
    DecodeValue, DerOrd, EncodeValue, Error, Header, Length, Reader, Result, StrRef, Writer,
};
use core::cmp::Ordering;

#[cfg(feature = "alloc")]
use crate::StrOwned;

/// Byte slice newtype which respects the `Length::max()` limit.
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub(crate) struct BytesRef<'a> {
    /// Precomputed `Length` (avoids possible panicking conversions)
    pub length: Length,

    /// Inner value
    pub inner: &'a [u8],
}

impl<'a> BytesRef<'a> {
    /// Constant value representing an empty byte slice.
    pub const EMPTY: Self = Self {
        length: Length::ZERO,
        inner: &[],
    };

    /// Create a new [`BytesRef`], ensuring that the provided `slice` value
    /// is shorter than `Length::max()`.
    pub fn new(slice: &'a [u8]) -> Result<Self> { unreachable!() 




}

    /// Borrow the inner byte slice
    pub fn as_slice(&self) -> &'a [u8] { unreachable!() 

}

    /// Get the [`Length`] of this [`BytesRef`]
    pub fn len(self) -> Length { unreachable!() 

}

    /// Is this [`BytesRef`] empty?
    pub fn is_empty(self) -> bool { unreachable!() 

}
}

impl AsRef<[u8]> for BytesRef<'_> {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl<'a> DecodeValue<'a> for BytesRef<'a> {
    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 

}
}

impl EncodeValue for BytesRef<'_> {
    fn value_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 

}
}

impl Default for BytesRef<'_> {
    fn default() -> Self { unreachable!() 




}
}

impl DerOrd for BytesRef<'_> {
    fn der_cmp(&self, other: &Self) -> Result<Ordering> { unreachable!() 

}
}

impl<'a> From<StrRef<'a>> for BytesRef<'a> {
    fn from(s: StrRef<'a>) -> BytesRef<'a> { unreachable!() 







}
}

#[cfg(feature = "alloc")]
impl<'a> From<&'a StrOwned> for BytesRef<'a> {
    fn from(s: &'a StrOwned) -> BytesRef<'a> { unreachable!() 







}
}

impl<'a> TryFrom<&'a [u8]> for BytesRef<'a> {
    type Error = Error;

    fn try_from(slice: &'a [u8]) -> Result<Self> { unreachable!() 

}
}

// Implement by hand because the derive would create invalid values.
// Make sure the length and the inner.len matches.
#[cfg(feature = "arbitrary")]
impl<'a> arbitrary::Arbitrary<'a> for BytesRef<'a> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> { unreachable!() 





}

    fn size_hint(depth: usize) -> (usize, Option<usize>) { unreachable!() 

}
}

#[cfg(feature = "alloc")]
mod allocating {
    use super::BytesRef;
    use crate::{referenced::RefToOwned, BytesOwned};

    impl<'a> RefToOwned<'a> for BytesRef<'a> {
        type Owned = BytesOwned;
        fn ref_to_owned(&self) -> Self::Owned { unreachable!() 

}
    }
}
