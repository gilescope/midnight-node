//! Common handling for types backed by `str` slices with enforcement of a
//! library-level length limitation i.e. `Length::max()`.

use crate::{BytesRef, DecodeValue, EncodeValue, Header, Length, Reader, Result, Writer};
use core::str;

/// String slice newtype which respects the [`Length::max`] limit.
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub struct StrRef<'a> {
    /// Inner value
    pub(crate) inner: &'a str,

    /// Precomputed `Length` (avoids possible panicking conversions)
    pub(crate) length: Length,
}

impl<'a> StrRef<'a> {
    /// Create a new [`StrRef`], ensuring that the byte representation of
    /// the provided `str` value is shorter than `Length::max()`.
    pub fn new(s: &'a str) -> Result<Self> { unreachable!() 




}

    /// Parse a [`StrRef`] from UTF-8 encoded bytes.
    pub fn from_bytes(bytes: &'a [u8]) -> Result<Self> { unreachable!() 

}

    /// Borrow the inner `str`
    pub fn as_str(&self) -> &'a str { unreachable!() 

}

    /// Borrow the inner byte slice
    pub fn as_bytes(&self) -> &'a [u8] { unreachable!() 

}

    /// Get the [`Length`] of this [`StrRef`]
    pub fn len(self) -> Length { unreachable!() 

}

    /// Is this [`StrRef`] empty?
    pub fn is_empty(self) -> bool { unreachable!() 

}
}

impl AsRef<str> for StrRef<'_> {
    fn as_ref(&self) -> &str { unreachable!() 

}
}

impl AsRef<[u8]> for StrRef<'_> {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl<'a> DecodeValue<'a> for StrRef<'a> {
    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 

}
}

impl<'a> EncodeValue for StrRef<'a> {
    fn value_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 

}
}

#[cfg(feature = "alloc")]
mod allocating {
    use super::StrRef;
    use crate::{referenced::RefToOwned, StrOwned};

    impl<'a> RefToOwned<'a> for StrRef<'a> {
        type Owned = StrOwned;
        fn ref_to_owned(&self) -> Self::Owned { unreachable!() 

}
    }
}
