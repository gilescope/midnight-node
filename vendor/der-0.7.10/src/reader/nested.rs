//! Reader type for consuming nested TLV records within a DER document.

use crate::{reader::Reader, Error, ErrorKind, Header, Length, Result};

/// Reader type used by [`Reader::read_nested`].
pub struct NestedReader<'i, R> {
    /// Inner reader type.
    inner: &'i mut R,

    /// Nested input length.
    input_len: Length,

    /// Position within the nested input.
    position: Length,
}

impl<'i, 'r, R: Reader<'r>> NestedReader<'i, R> {
    /// Create a new nested reader which can read the given [`Length`].
    pub(crate) fn new(inner: &'i mut R, len: Length) -> Result<Self> { unreachable!() 













}

    /// Move the position cursor the given length, returning an error if there
    /// isn't enough remaining data in the nested input.
    fn advance_position(&mut self, len: Length) -> Result<()> { unreachable!() 












}
}

impl<'i, 'r, R: Reader<'r>> Reader<'r> for NestedReader<'i, R> {
    fn input_len(&self) -> Length { unreachable!() 

}

    fn peek_byte(&self) -> Option<u8> { unreachable!() 





}

    fn peek_header(&self) -> Result<Header> { unreachable!() 






}

    fn position(&self) -> Length { unreachable!() 

}

    fn read_slice(&mut self, len: Length) -> Result<&'r [u8]> { unreachable!() 


}

    fn error(&mut self, kind: ErrorKind) -> Error { unreachable!() 

}

    fn offset(&self) -> Length { unreachable!() 

}

    fn read_into<'o>(&mut self, out: &'o mut [u8]) -> Result<&'o [u8]> { unreachable!() 


}
}
