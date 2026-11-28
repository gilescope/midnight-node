//! Reader trait.

#[cfg(feature = "pem")]
pub(crate) mod pem;
pub(crate) mod slice;

mod position;

use crate::{
    Decode, DecodeValue, Encode, EncodingRules, Error, ErrorKind, FixedTag, Header, Length, Tag,
    TagMode, TagNumber, asn1::ContextSpecific,
};

#[cfg(feature = "alloc")]
use alloc::vec::Vec;

#[cfg(feature = "ber")]
use crate::length::indefinite::read_eoc;

/// Maximum nesting depth for readers and BER indefinite-length scanning.
pub(crate) const MAX_NESTING_DEPTH: usize = 64;

/// Reader trait which reads DER-encoded input.
pub trait Reader<'r>: Clone {
    /// Does this reader support the `read_slice` method? (i.e. can it borrow from his input?)
    const CAN_READ_SLICE: bool;

    /// Get the [`EncodingRules`] which should be applied when decoding the input.
    fn encoding_rules(&self) -> EncodingRules;

    /// Get the length of the input.
    fn input_len(&self) -> Length;

    /// Get the position within the buffer.
    fn position(&self) -> Length;

    /// Read nested data of the given length.
    ///
    /// # Errors
    /// If `f` returns an error.
    fn read_nested<T, F, E>(&mut self, len: Length, f: F) -> Result<T, E>
    where
        E: From<Error>,
        F: FnOnce(&mut Self) -> Result<T, E>;

    /// Attempt to read data borrowed directly from the input as a slice,
    /// updating the internal cursor position.
    ///
    /// # Errors
    /// - `Err(ErrorKind::Incomplete)` if there is not enough data
    /// - `Err(ErrorKind::Reader)` if the reader can't borrow from the input
    fn read_slice(&mut self, len: Length) -> Result<&'r [u8], Error>;

    /// Attempt to decode an ASN.1 `CONTEXT-SPECIFIC` field with the
    /// provided [`TagNumber`].
    ///
    /// # Errors
    /// If a decoding error occurred.
    fn context_specific<T>(
        &mut self,
        tag_number: TagNumber,
        tag_mode: TagMode,
    ) -> Result<Option<T>, T::Error>
    where
        T: DecodeValue<'r> + FixedTag + 'r,
    { unreachable!() 





}

    /// Decode a value which impls the [`Decode`] trait.
    ///
    /// # Errors
    /// Returns `T::Error` if a decoding error occurred.
    fn decode<T: Decode<'r>>(&mut self) -> Result<T, T::Error> { unreachable!() 

}

    /// Drain the given amount of data from the reader, discarding it.
    ///
    /// # Errors
    /// If an error occurred reading the given `amount` of data.
    fn drain(&mut self, mut amount: Length) -> Result<(), Error> { unreachable!() 


















}

    /// Return an error with the given [`ErrorKind`], annotating it with
    /// context about where the error occurred.
    fn error(&mut self, kind: ErrorKind) -> Error { unreachable!() 

}

    /// Finish decoding, returning `Ok(())` if there is no
    /// remaining data, or an error otherwise.
    ///
    /// # Errors
    /// If there is trailing data remaining in the reader.
    fn finish(self) -> Result<(), Error> { unreachable!() 









}

    /// Have we read all input data?
    fn is_finished(&self) -> bool { unreachable!() 

}

    /// Offset within the original input stream.
    ///
    /// This is used for error reporting, and doesn't need to be overridden
    /// by any reader implementations (except for the built-in `NestedReader`,
    /// which consumes nested input messages)
    fn offset(&self) -> Length { unreachable!() 

}

    /// Peek at the next byte of input without modifying the cursor.
    fn peek_byte(&self) -> Option<u8> { unreachable!() 


}

    /// Peek at the decoded data without updating the internal state, writing into the provided
    /// output buffer. Attempts to fill the entire buffer.
    ///
    /// # Errors
    /// If there is not enough data.
    fn peek_into(&self, buf: &mut [u8]) -> Result<(), Error> { unreachable!() 



}

    /// Peek forward in the input data, attempting to decode a [`Header`] from
    /// the data at the current position in the decoder.
    ///
    /// Does not modify the decoder's state.
    ///
    /// # Errors
    /// If [`Header::peek`] returns an error.
    #[deprecated(since = "0.8.0", note = "use `Header::peek` instead")]
    fn peek_header(&self) -> Result<Header, Error> { unreachable!() 

}

    /// Peek at the next tag in the reader.
    ///
    /// # Errors
    /// If [`Tag::peek`] returns an error.
    #[deprecated(since = "0.8.0", note = "use `Tag::peek` instead")]
    fn peek_tag(&self) -> Result<Tag, Error> { unreachable!() 

}

    /// Read a single byte.
    ///
    /// # Errors
    /// If the byte could not be read.
    fn read_byte(&mut self) -> Result<u8, Error> { unreachable!() 



}

    /// Attempt to read input data, writing it into the provided buffer, and
    /// returning a slice on success.
    ///
    /// # Errors
    /// - `ErrorKind::Incomplete` if there is not enough data
    fn read_into<'o>(&mut self, buf: &'o mut [u8]) -> Result<&'o [u8], Error> { unreachable!() 



}

    /// Read a byte vector of the given length.
    ///
    /// # Errors
    /// If a read error occurred.
    #[cfg(feature = "alloc")]
    fn read_vec(&mut self, len: Length) -> Result<Vec<u8>, Error> { unreachable!() 



}

    /// Get the number of bytes still remaining in the buffer.
    fn remaining_len(&self) -> Length { unreachable!() 


}

    /// Read an ASN.1 `SEQUENCE`, creating a nested [`Reader`] for the body and
    /// calling the provided closure with it.
    ///
    /// # Errors
    /// If `f` returns an error, or if a decoding error occurred.
    fn sequence<F, T, E>(&mut self, f: F) -> Result<T, E>
    where
        F: FnOnce(&mut Self) -> Result<T, E>,
        E: From<Error>,
    { unreachable!() 



}

    /// Obtain a slice of bytes containing a complete TLV production suitable for parsing later.
    ///
    /// # Errors
    /// If a decoding error occurred, or a length calculation overflowed.
    fn tlv_bytes(&mut self) -> Result<&'r [u8], Error> { unreachable!() 



}
}

/// Read a value (i.e. the "V" part of a "TLV" field) using the provided header.
///
/// This calls the provided function `f` with a nested reader created using
/// [`Reader::read_nested`].
pub(crate) fn read_value<'r, R, T, F, E>(reader: &mut R, header: Header, f: F) -> Result<T, E>
where
    R: Reader<'r>,
    E: From<Error>,
    F: FnOnce(&mut R, Header) -> Result<T, E>,
{ unreachable!() 












}
