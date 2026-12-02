//! ASN.1 DER headers.

use crate::{Decode, DerOrd, Encode, ErrorKind, Length, Reader, Result, Tag, Writer};
use core::cmp::Ordering;

/// ASN.1 DER headers: tag + length component of TLV-encoded values
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Header {
    /// Tag representing the type of the encoded value
    pub tag: Tag,

    /// Length of the encoded value
    pub length: Length,
}

impl Header {
    /// Create a new [`Header`] from a [`Tag`] and a specified length.
    ///
    /// Returns an error if the length exceeds the limits of [`Length`].
    pub fn new(tag: Tag, length: impl TryInto<Length>) -> Result<Self> { unreachable!() 


}
}

impl<'a> Decode<'a> for Header {
    fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Header> { unreachable!() 











}
}

impl Encode for Header {
    fn encoded_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 


}
}

impl DerOrd for Header {
    fn der_cmp(&self, other: &Self) -> Result<Ordering> { unreachable!() 




}
}
