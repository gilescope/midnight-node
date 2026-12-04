//! Slice writer.

use crate::{
    Encode, EncodeValue, ErrorKind, Header, Length, Result, Tag, TagMode, TagNumber, Tagged,
    Writer, asn1::*,
};

/// [`Writer`] which encodes DER into a mutable output byte slice.
#[derive(Debug)]
pub struct SliceWriter<'a> {
    /// Buffer into which DER-encoded message is written
    bytes: &'a mut [u8],

    /// Has the encoding operation failed?
    failed: bool,

    /// Total number of bytes written to buffer so far
    position: Length,
}

impl<'a> SliceWriter<'a> {
    /// Create a new writer with the given byte slice as a backing buffer.
    pub fn new(bytes: &'a mut [u8]) -> Self { unreachable!() 





}

    /// Encode a value which impls the [`Encode`] trait.
    ///
    /// # Errors
    /// Returns an error if encoding failed.
    pub fn encode<T: Encode>(&mut self, encodable: &T) -> Result<()> { unreachable!() 








}

    /// Return an error with the given [`ErrorKind`], annotating it with
    /// context about where the error occurred.
    ///
    /// # Errors
    /// This function is designed to generate errors.
    pub fn error<T>(&mut self, kind: ErrorKind) -> Result<T> { unreachable!() 


}


    /// Finish encoding to the buffer, returning a slice containing the data
    /// written to the buffer.
    ///
    /// # Errors
    /// If we're overlength, or writing already failed.
    pub fn finish(self) -> Result<&'a [u8]> { unreachable!() 









}



}

impl Writer for SliceWriter<'_> {
    fn write(&mut self, slice: &[u8]) -> Result<()> { unreachable!() 


}
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::SliceWriter;
    use crate::{Encode, ErrorKind, Length};

    #[test]
    fn overlength_message() {
        let mut buffer = [];
        let mut writer = SliceWriter::new(&mut buffer);
        let err = false.encode(&mut writer).err().unwrap();
        assert_eq!(err.kind(), ErrorKind::Overlength);
        assert_eq!(err.position(), Some(Length::ONE));
    }
}
