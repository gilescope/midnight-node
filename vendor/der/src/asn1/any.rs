//! ASN.1 `ANY` type.

#![cfg_attr(feature = "arbitrary", allow(clippy::arithmetic_side_effects))]

use crate::{
    BytesRef, Choice, Decode, DecodeValue, DerOrd, EncodeValue, EncodingRules, Error, ErrorKind,
    Header, Length, Reader, SliceReader, Tag, Tagged, ValueOrd, Writer,
};
use core::cmp::Ordering;

/// ASN.1 `ANY`: represents any explicitly tagged ASN.1 value.
///
/// This is a zero-copy reference type which borrows from the input data.
///
/// Technically `ANY` hasn't been a recommended part of ASN.1 since the X.209
/// revision from 1988. It was deprecated and replaced by Information Object
/// Classes in X.680 in 1994, and X.690 no longer refers to it whatsoever.
///
/// Nevertheless, this crate defines an `ANY` type as it remains a familiar
/// and useful concept which is still extensively used in things like
/// PKI-related RFCs.
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct AnyRef<'a> {
    /// Tag representing the type of the encoded value.
    tag: Tag,

    /// Inner value encoded as bytes.
    value: &'a BytesRef,
}

impl<'a> AnyRef<'a> {
    /// [`AnyRef`] representation of the ASN.1 `NULL` type.
    pub const NULL: Self = Self {
        tag: Tag::Null,
        value: BytesRef::new_unchecked(&[]),
    };

    /// Create a new [`AnyRef`] from the provided [`Tag`] and DER bytes.
    ///
    /// # Errors
    /// Returns [`Error`] with [`ErrorKind::Length`] if `bytes` is too long.
    pub const fn new(tag: Tag, bytes: &'a [u8]) -> Result<Self, Error> {
        match BytesRef::new(bytes) {
            Ok(value) => Ok(Self { tag, value }),
            Err(_) => Err(Error::from_kind(ErrorKind::Length { tag })),
        }
    }

    /// Infallible creation of an [`AnyRef`] from a [`BytesRef`].
    pub(crate) fn from_tag_and_value(tag: Tag, value: &'a BytesRef) -> Self { unreachable!() 

}

    /// Get the raw value for this [`AnyRef`] type as a byte slice.
    #[must_use]
    pub fn value(self) -> &'a [u8] { unreachable!() 

}

    /// Returns [`Tag`] and [`Length`] of self.
    #[must_use]
    pub fn header(&self) -> Header { unreachable!() 

}

    /// Attempt to decode this [`AnyRef`] type into the inner value.
    ///
    /// # Errors
    /// Returns `T::Error` if a decoding error occurred.
    pub fn decode_as<T>(self) -> Result<T, <T as DecodeValue<'a>>::Error>
    where
        T: Choice<'a> + DecodeValue<'a>,
    { unreachable!() 

}

    /// Attempt to decode this [`AnyRef`] type into the inner value.
    ///
    /// # Errors
    /// Returns `T::Error` if a decoding error occurred.
    pub fn decode_as_encoding<T>(
        self,
        encoding: EncodingRules,
    ) -> Result<T, <T as DecodeValue<'a>>::Error>
    where
        T: Choice<'a> + DecodeValue<'a>,
    { unreachable!() 








}

    /// Is this value an ASN.1 `NULL` value?
    #[must_use]
    pub fn is_null(self) -> bool { unreachable!() 

}

    /// Attempt to decode this value an ASN.1 `SEQUENCE`, creating a new
    /// nested reader and calling the provided argument with it.
    ///
    /// # Errors
    /// Returns `E` in the event an error is returned from `F` or if a decoding error occurs.
    pub fn sequence<F, T, E>(self, f: F) -> Result<T, E>
    where
        F: FnOnce(&mut SliceReader<'a>) -> Result<T, E>,
        E: From<Error>,
    { unreachable!() 





}
}

impl<'a> Choice<'a> for AnyRef<'a> {
    fn can_decode(_: Tag) -> bool { unreachable!() 

}
}

impl<'a> Decode<'a> for AnyRef<'a> {
    type Error = Error;

    fn decode<R: Reader<'a>>(reader: &mut R) -> Result<AnyRef<'a>, Error> { unreachable!() 


}
}

impl<'a> DecodeValue<'a> for AnyRef<'a> {
    type Error = Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self, Error> { unreachable!() 




}
}

impl EncodeValue for AnyRef<'_> {
    fn value_len(&self) -> Result<Length, Error> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 

}
}

impl Tagged for AnyRef<'_> {
    fn tag(&self) -> Tag { unreachable!() 

}
}

impl ValueOrd for AnyRef<'_> {
    fn value_cmp(&self, other: &Self) -> Result<Ordering, Error> { unreachable!() 

}
}

impl<'a> From<AnyRef<'a>> for &'a BytesRef {
    fn from(any: AnyRef<'a>) -> &'a BytesRef { unreachable!() 

}
}

impl<'a> TryFrom<&'a [u8]> for AnyRef<'a> {
    type Error = Error;

    fn try_from(bytes: &'a [u8]) -> Result<AnyRef<'a>, Error> { unreachable!() 

}
}

#[cfg(feature = "alloc")]
pub use self::allocating::Any;

#[cfg(feature = "alloc")]
mod allocating {
    use super::*;
    use crate::{BytesOwned, encode::encode_value_to_slice, reader::read_value, referenced::*};
    use alloc::boxed::Box;

    /// ASN.1 `ANY`: represents any explicitly tagged ASN.1 value.
    ///
    /// This type provides the same functionality as [`AnyRef`] but owns the
    /// backing data.
    #[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
    #[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
    pub struct Any {
        /// Tag representing the type of the encoded value.
        tag: Tag,

        /// Inner value encoded as bytes.
        value: BytesOwned,
    }

    impl Any {
        /// Create a new [`Any`] from the provided [`Tag`] and DER bytes.
        ///
        /// # Errors
        /// If `bytes` is too long.
        pub fn new(tag: Tag, bytes: impl Into<Box<[u8]>>) -> Result<Self, Error> { unreachable!() 


}

        /// Allow access to value
        #[must_use]
        pub fn value(&self) -> &[u8] { unreachable!() 

}

        /// Returns [`Tag`] and [`Length`] of self.
        #[must_use]
        pub fn header(&self) -> Header { unreachable!() 

}

        /// Attempt to decode this [`Any`] type into the inner value.
        ///
        /// # Errors
        /// Returns `T::Error` if a decoding error occurred.
        pub fn decode_as<'a, T>(&'a self) -> Result<T, <T as DecodeValue<'a>>::Error>
        where
            T: Choice<'a> + DecodeValue<'a>,
        { unreachable!() 

}

        /// Attempt to decode this [`Any`] type into the inner value with the given encoding rules.
        ///
        /// # Errors
        /// Returns `T::Error` if a decoding error occurred.
        pub fn decode_as_encoding<'a, T>(
            &'a self,
            encoding: EncodingRules,
        ) -> Result<T, <T as DecodeValue<'a>>::Error>
        where
            T: Choice<'a> + DecodeValue<'a>,
        { unreachable!() 

}

        /// Encode the provided type as an [`Any`] value.
        ///
        /// # Errors
        /// If an encoding error occurred.
        pub fn encode_from<T>(msg: &T) -> Result<Self, Error>
        where
            T: Tagged + EncodeValue,
        { unreachable!() 




}

        /// Attempt to decode this value an ASN.1 `SEQUENCE`, creating a new
        /// nested reader and calling the provided argument with it.
        ///
        /// # Errors
        /// If a decoding error occurred.
        pub fn sequence<'a, F, T, E>(&'a self, f: F) -> Result<T, E>
        where
            F: FnOnce(&mut SliceReader<'a>) -> Result<T, E>,
            E: From<Error>,
        { unreachable!() 

}

        /// [`Any`] representation of the ASN.1 `NULL` type.
        #[must_use]
        pub fn null() -> Self { unreachable!() 




}

        /// Create a new [`AnyRef`] from the provided [`Any`] owned tag and bytes.
        #[must_use]
        pub fn to_ref(&self) -> AnyRef<'_> { unreachable!() 




}
    }

    impl Choice<'_> for Any {
        fn can_decode(_: Tag) -> bool { unreachable!() 

}
    }

    impl<'a> Decode<'a> for Any {
        type Error = Error;

        fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Self, Error> { unreachable!() 


}
    }

    impl<'a> DecodeValue<'a> for Any {
        type Error = Error;

        fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self, Error> { unreachable!() 




}
    }

    impl EncodeValue for Any {
        fn value_len(&self) -> Result<Length, Error> { unreachable!() 

}

        fn encode_value(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 

}
    }

    impl<'a> From<&'a Any> for AnyRef<'a> {
        fn from(any: &'a Any) -> AnyRef<'a> { unreachable!() 

}
    }

    impl Tagged for Any {
        fn tag(&self) -> Tag { unreachable!() 

}
    }

    impl ValueOrd for Any {
        fn value_cmp(&self, other: &Self) -> Result<Ordering, Error> { unreachable!() 

}
    }

    impl<'a, T> From<T> for Any
    where
        T: Into<AnyRef<'a>>,
    {
        fn from(input: T) -> Any { unreachable!() 





}
    }

    impl<'a> RefToOwned<'a> for AnyRef<'a> {
        type Owned = Any;
        fn ref_to_owned(&self) -> Self::Owned { unreachable!() 




}
    }

    impl OwnedToRef for Any {
        type Borrowed<'a> = AnyRef<'a>;
        fn owned_to_ref(&self) -> Self::Borrowed<'_> { unreachable!() 

}
    }

    impl Any {
        /// Is this value an ASN.1 `NULL` value?
        #[must_use]
        pub fn is_null(&self) -> bool { unreachable!() 

}
    }
}
