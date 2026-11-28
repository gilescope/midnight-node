//! ASN.1 `OCTET STRING` support.

use crate::{
    BytesRef, Decode, DecodeValue, EncodeValue, Error, ErrorKind, FixedTag, Header, Length, Reader,
    Tag, Writer, asn1::AnyRef, ord::OrdIsValueOrd,
};

/// ASN.1 `OCTET STRING` type: borrowed form.
///
/// Octet strings represent contiguous sequences of octets, a.k.a. bytes.
///
/// This is a zero-copy reference type which borrows from the input data.
#[derive(Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct OctetStringRef {
    /// Inner value
    inner: BytesRef,
}

impl OctetStringRef {
    /// Create a new ASN.1 `OCTET STRING` from a byte slice.
    ///
    /// # Errors
    /// Returns [`Error`] with [`ErrorKind::Length`] in the event `slice` is too long.
    pub fn new(slice: &[u8]) -> Result<&Self, Error> { unreachable!() 



}

    /// Create an [`OctetStringRef`] from a [`BytesRef`].
    ///
    /// Implemented as an inherent method to keep [`BytesRef`] out of the public API.
    fn from_bytes_ref(bytes_ref: &BytesRef) -> &Self { unreachable!() 





}

    /// Borrow the inner byte slice.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] { unreachable!() 

}

    /// Get the length of the inner byte slice.
    #[must_use]
    pub fn len(&self) -> Length { unreachable!() 

}

    /// Is the inner byte slice empty?
    #[must_use]
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// Parse `T` from this `OCTET STRING`'s contents.
    ///
    /// # Errors
    /// Returns `T::Error` in the event a decoding error occurred.
    pub fn decode_into<'a, T: Decode<'a>>(&'a self) -> Result<T, T::Error> { unreachable!() 

}
}

impl_any_conversions!(&'a OctetStringRef, 'a);

impl AsRef<[u8]> for OctetStringRef {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl<'a> DecodeValue<'a> for &'a OctetStringRef {
    type Error = Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self, Error> { unreachable!() 

}
}

impl EncodeValue for &OctetStringRef {
    fn value_len(&self) -> Result<Length, Error> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 

}
}

impl FixedTag for OctetStringRef {
    const TAG: Tag = Tag::OctetString;
}
impl FixedTag for &OctetStringRef {
    const TAG: Tag = Tag::OctetString;
}

impl OrdIsValueOrd for &OctetStringRef {}

impl<'a> From<&'a OctetStringRef> for AnyRef<'a> {
    fn from(octet_string: &'a OctetStringRef) -> AnyRef<'a> { unreachable!() 

}
}

impl<'a> From<&'a OctetStringRef> for &'a [u8] {
    fn from(octet_string: &'a OctetStringRef) -> &'a [u8] { unreachable!() 

}
}

impl<'a> TryFrom<&'a [u8]> for &'a OctetStringRef {
    type Error = Error;

    fn try_from(byte_slice: &'a [u8]) -> Result<Self, Error> { unreachable!() 

}
}

/// Hack for simplifying the custom derive use case.
impl<'a> TryFrom<&&'a [u8]> for &'a OctetStringRef {
    type Error = Error;

    fn try_from(byte_slice: &&'a [u8]) -> Result<Self, Error> { unreachable!() 

}
}

impl<'a, const N: usize> TryFrom<&'a [u8; N]> for &'a OctetStringRef {
    type Error = Error;

    fn try_from(byte_slice: &'a [u8; N]) -> Result<Self, Error> { unreachable!() 

}
}

impl<'a, const N: usize> TryFrom<&'a OctetStringRef> for [u8; N] {
    type Error = Error;

    fn try_from(octet_string: &'a OctetStringRef) -> Result<Self, Self::Error> { unreachable!() 




}
}

#[cfg(feature = "heapless")]
impl<const N: usize> TryFrom<&OctetStringRef> for heapless::Vec<u8, N> {
    type Error = Error;

    fn try_from(octet_string: &OctetStringRef) -> Result<Self, Self::Error> { unreachable!() 




}
}

#[cfg(feature = "heapless")]
impl<'a, const N: usize> TryFrom<&'a heapless::Vec<u8, N>> for &'a OctetStringRef {
    type Error = Error;

    fn try_from(byte_vec: &'a heapless::Vec<u8, N>) -> Result<Self, Error> { unreachable!() 

}
}

#[cfg(feature = "alloc")]
pub use self::allocating::OctetString;

#[cfg(feature = "alloc")]
mod allocating {
    use super::*;
    use crate::BytesOwned;
    use alloc::{
        borrow::{Borrow, Cow, ToOwned},
        boxed::Box,
        vec::Vec,
    };

    /// ASN.1 `OCTET STRING` type: owned form.
    ///
    /// Octet strings represent contiguous sequences of octets, a.k.a. bytes.
    ///
    /// This type provides the same functionality as [`OctetStringRef`] but owns
    /// the backing data.
    #[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
    pub struct OctetString {
        /// Inner bytestring type.
        pub(super) inner: BytesOwned,
    }

    impl OctetString {
        /// Create a new ASN.1 `OCTET STRING`.
        ///
        /// # Errors
        /// If `bytes` is too long.
        pub fn new(bytes: impl Into<Box<[u8]>>) -> Result<Self, Error> { unreachable!() 






}

        /// Borrow the inner byte slice.
        #[must_use]
        pub fn as_bytes(&self) -> &[u8] { unreachable!() 

}

        /// Take ownership of the octet string.
        #[must_use]
        pub fn into_bytes(self) -> Box<[u8]> { unreachable!() 

}

        /// Get the length of the inner byte slice.
        #[must_use]
        pub fn len(&self) -> Length { unreachable!() 

}

        /// Is the inner byte slice empty?
        #[must_use]
        pub fn is_empty(&self) -> bool { unreachable!() 

}
    }

    impl_any_conversions!(OctetString);

    impl AsRef<[u8]> for OctetString {
        fn as_ref(&self) -> &[u8] { unreachable!() 

}
    }

    impl Borrow<OctetStringRef> for OctetString {
        fn borrow(&self) -> &OctetStringRef { unreachable!() 

}
    }

    impl<'a> DecodeValue<'a> for OctetString {
        type Error = Error;

        fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self, Error> { unreachable!() 


}
    }

    impl EncodeValue for OctetString {
        fn value_len(&self) -> Result<Length, Error> { unreachable!() 

}

        fn encode_value(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 

}
    }

    impl FixedTag for OctetString {
        const TAG: Tag = Tag::OctetString;
    }

    impl OrdIsValueOrd for OctetString {}

    impl<'a> From<&'a OctetString> for &'a OctetStringRef {
        fn from(octet_string: &'a OctetString) -> &'a OctetStringRef { unreachable!() 

}
    }

    impl From<&OctetStringRef> for OctetString {
        fn from(octet_string_ref: &OctetStringRef) -> OctetString { unreachable!() 



}
    }

    impl From<&OctetStringRef> for Vec<u8> {
        fn from(octet_string: &OctetStringRef) -> Vec<u8> { unreachable!() 

}
    }

    /// Hack for simplifying the custom derive use case.
    impl<'a> TryFrom<&'a Vec<u8>> for &'a OctetStringRef {
        type Error = Error;

        fn try_from(byte_vec: &'a Vec<u8>) -> Result<Self, Error> { unreachable!() 

}
    }

    impl From<OctetString> for Vec<u8> {
        fn from(octet_string: OctetString) -> Vec<u8> { unreachable!() 

}
    }

    impl ToOwned for OctetStringRef {
        type Owned = OctetString;

        fn to_owned(&self) -> OctetString { unreachable!() 

}
    }

    impl<'a> TryFrom<&'a Cow<'a, [u8]>> for &'a OctetStringRef {
        type Error = Error;

        fn try_from(byte_slice: &'a Cow<'a, [u8]>) -> Result<Self, Error> { unreachable!() 

}
    }

    impl<'a> TryFrom<&'a OctetStringRef> for Cow<'a, [u8]> {
        type Error = Error;

        fn try_from(octet_string: &'a OctetStringRef) -> Result<Self, Self::Error> { unreachable!() 

}
    }

    // Implement by hand because the derive would create invalid values.
    // Use the constructor to create a valid value.
    #[cfg(feature = "arbitrary")]
    impl<'a> arbitrary::Arbitrary<'a> for OctetString {
        fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> { unreachable!() 

}

        fn size_hint(depth: usize) -> (usize, Option<usize>) { unreachable!() 

}
    }
}

#[cfg(feature = "bytes")]
mod bytes {
    use super::{OctetString, OctetStringRef};
    use crate::{
        DecodeValue, EncodeValue, Error, FixedTag, Header, Length, Reader, Result, Tag, Writer,
    };
    use alloc::vec::Vec;
    use bytes::Bytes;

    impl<'a> DecodeValue<'a> for Bytes {
        type Error = Error;

        fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 

}
    }

    impl EncodeValue for Bytes {
        fn value_len(&self) -> Result<Length> { unreachable!() 

}

        fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 

}
    }

    impl FixedTag for Bytes {
        const TAG: Tag = Tag::OctetString;
    }

    impl From<&OctetStringRef> for Bytes {
        fn from(octet_string: &OctetStringRef) -> Bytes { unreachable!() 

}
    }

    impl From<OctetString> for Bytes {
        fn from(octet_string: OctetString) -> Bytes { unreachable!() 

}
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::{
        Decode,
        asn1::{OctetStringRef, PrintableStringRef},
    };
    use hex_literal::hex;

    #[cfg(feature = "alloc")]
    use {crate::Encode, alloc::borrow::Cow};

    #[test]
    fn octet_string_decode() {
        // PrintableString "hi"
        const EXAMPLE: &[u8] = &hex!(
            "040c" // primitive definite length OCTET STRING
            "48656c6c6f2c20776f726c64" // "Hello, world"
        );

        let decoded = <&OctetStringRef>::from_der(EXAMPLE).unwrap();
        assert_eq!(decoded.as_bytes(), b"Hello, world");
    }

    #[test]
    fn octet_string_decode_into() {
        // PrintableString "hi"
        let der = b"\x13\x02\x68\x69";
        let oct = OctetStringRef::new(der).unwrap();

        let res = oct.decode_into::<PrintableStringRef<'_>>().unwrap();
        assert_eq!(AsRef::<str>::as_ref(&res), "hi");
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn cow_octet_string_decode_and_encode() {
        // PrintableString "hi"
        const EXAMPLE: &[u8] = &hex!(
            "040c" // primitive definite length OCTET STRING
            "48656c6c6f2c20776f726c64" // "Hello, world"
        );

        let decoded = Cow::<OctetStringRef>::from_der(EXAMPLE).unwrap();
        assert_eq!(decoded.as_bytes(), b"Hello, world");

        let encoded = decoded.to_der().unwrap();
        assert_eq!(EXAMPLE, encoded);
    }

    #[test]
    #[cfg(all(feature = "alloc", feature = "ber"))]
    fn decode_ber_primitive_definite() {
        use crate::{Decode, asn1::OctetString};
        use hex_literal::hex;

        const EXAMPLE: &[u8] = &hex!(
            "040c" // primitive definite length OCTET STRING
            "48656c6c6f2c20776f726c64" // "Hello, world"
        );

        let decoded = OctetString::from_ber(EXAMPLE).unwrap();
        assert_eq!(decoded.as_bytes(), b"Hello, world");

        let decoded = OctetString::from_der(EXAMPLE).unwrap();
        assert_eq!(decoded.as_bytes(), b"Hello, world");
    }

    #[test]
    #[cfg(all(feature = "alloc", feature = "ber"))]
    fn decode_ber_constructed_indefinite() {
        use crate::{Decode, asn1::OctetString};
        use hex_literal::hex;

        const EXAMPLE_BER: &[u8] = &hex!(
            "2480" // Constructed indefinite length OCTET STRING
            "040648656c6c6f2c" // Segment containing "Hello,"
            "040620776f726c64" // Segment containing " world"
            "0000" // End-of-contents marker
        );

        let decoded = OctetString::from_ber(EXAMPLE_BER).unwrap();
        assert_eq!(decoded.as_bytes(), b"Hello, world");
    }

    #[test]
    #[cfg(all(feature = "alloc", feature = "ber"))]
    fn decode_ber_constructed_definite() {
        use crate::{Decode, Error, ErrorKind, Length, Tag, asn1::OctetString};
        use hex_literal::hex;

        const EXAMPLE_BER: &[u8] = &hex!(
            "2410" // Constructed definite length OCTET STRING
            "040648656c6c6f2c" // Segment containing "Hello,"
            "040620776f726c64" // Segment containing " world"
        );

        let err = OctetString::from_ber(EXAMPLE_BER).err().unwrap();
        let expected = Error::new(
            ErrorKind::Noncanonical {
                tag: Tag::OctetString,
            },
            Length::new(1),
        );
        assert_eq!(expected, err);
    }

    #[test]
    #[cfg(all(feature = "alloc", feature = "ber"))]
    fn decode_context_specific_ber_explicit() {
        use crate::{
            EncodingRules, SliceReader, TagNumber,
            asn1::{ContextSpecific, OctetString},
        };
        use hex_literal::hex;

        let tag_number = TagNumber(0);

        const EXAMPLE_BER: &[u8] = &hex!(
            "A080" // indefinite length explicit tag
            "2480" // Constructed indefinite length OCTET STRING
            "040648656c6c6f2c" // Segment containing "Hello,"
            "040620776f726c64" // Segment containing " world"
            "0000" // End-of-contents marker
            "0000" // End-of-contents marker
        );

        let mut reader =
            SliceReader::new_with_encoding_rules(EXAMPLE_BER, EncodingRules::Ber).unwrap();

        let decoded = ContextSpecific::<OctetString>::decode_explicit(&mut reader, tag_number)
            .unwrap()
            .unwrap()
            .value;

        assert_eq!(decoded.as_bytes(), b"Hello, world");
    }

    #[test]
    #[cfg(all(feature = "alloc", feature = "ber"))]
    fn decode_context_specific_ber_implicit() {
        use crate::{
            EncodingRules, SliceReader, TagNumber,
            asn1::{ContextSpecific, OctetString},
        };
        use hex_literal::hex;

        let tag_number = TagNumber(0);

        const EXAMPLE_BER: &[u8] = &hex!(
            "A080" // implicit tag, constructed indefinite length OCTET STRING
            "040648656c6c6f2c" // Segment containing "Hello,"
            "040620776f726c64" // Segment containing " world"
            "0000" // End-of-contents marker
        );

        let mut reader =
            SliceReader::new_with_encoding_rules(EXAMPLE_BER, EncodingRules::Ber).unwrap();

        let decoded = ContextSpecific::<OctetString>::decode_implicit(&mut reader, tag_number)
            .unwrap()
            .unwrap()
            .value;

        assert_eq!(decoded.as_bytes(), b"Hello, world");
    }

    #[test]
    #[cfg(all(feature = "alloc", feature = "ber"))]
    fn decode_ber_recursive_unsupported() {
        use crate::{Decode, Error, ErrorKind, Length, asn1::OctetString};
        use hex_literal::hex;

        const EXAMPLE_BER: &[u8] = &hex!(
            "2480" // Constructed indefinite length OCTET STRING
                "2480" // Constructed indefinite length OCTET STRING
                    "040648656c6c6f2c" // Segment containing "Hello,"
                    "040620776f726c64" // Segment containing " world"
                "0000" // End-of-contents marker
                "040620776f726c64" // Segment containing " world"
            "0000" // End-of-contents marker
        );

        let err = OctetString::from_ber(EXAMPLE_BER).err().unwrap();
        let expected = Error::new(ErrorKind::IndefiniteLength, Length::new(4));
        assert_eq!(expected, err);
    }
}
