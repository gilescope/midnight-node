//! Common handling for types backed by `str` slices with enforcement of a
//! library-level length limitation i.e. `Length::max()`.

use crate::{BytesRef, DecodeValue, EncodeValue, Error, Header, Length, Reader, Result, Writer};
use core::str;

/// String slice newtype which respects the [`Length::max`] limit.
#[derive(Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct StringRef(str);

impl StringRef {
    /// Create a new [`StringRef`], ensuring that the byte representation of
    /// the provided `str` value is shorter than `Length::max()`.
    pub const fn new(s: &str) -> Result<&Self> {
        match Length::new_usize(s.len()) {
            Ok(_) => Ok(Self::new_unchecked(s)),
            Err(err) => Err(err),
        }
    }

    /// Perform a raw conversion of a `str` to `Self` without first performing a length check.
    pub(crate) const fn new_unchecked(s: &str) -> &Self {
        // SAFETY: `Self` is a `repr(transparent)` newtype for `str`
        #[allow(unsafe_code)]
        unsafe {
            &*(core::ptr::from_ref::<str>(s) as *const Self)
        }
    }

    /// Parse a [`StringRef`] from UTF-8 encoded bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<&Self> { unreachable!() 

}

    /// Borrow the inner `str`.
    pub fn as_str(&self) -> &str { unreachable!() 

}

    /// Borrow the inner byte slice.
    pub fn as_bytes(&self) -> &[u8] { unreachable!() 

}

    /// Get the [`Length`] of this [`StringRef`].
    pub fn len(&self) -> Length { unreachable!() 




}

    /// Is this [`StringRef`] empty?
    pub fn is_empty(&self) -> bool { unreachable!() 

}
}

impl AsRef<str> for StringRef {
    fn as_ref(&self) -> &str { unreachable!() 

}
}

impl AsRef<[u8]> for StringRef {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl AsRef<BytesRef> for StringRef {
    fn as_ref(&self) -> &BytesRef { unreachable!() 

}
}

impl<'a> DecodeValue<'a> for &'a StringRef {
    type Error = Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 

}
}

impl EncodeValue for StringRef {
    fn value_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 

}
}

#[cfg(feature = "alloc")]
pub(crate) mod allocating {
    use super::StringRef;
    use crate::{
        BytesRef, DecodeValue, EncodeValue, Error, Header, Length, Reader, Result, Writer,
    };
    use alloc::{borrow::ToOwned, string::String};
    use core::{borrow::Borrow, ops::Deref, str};

    /// String newtype which respects the [`Length::max`] limit.
    #[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct StringOwned {
        /// Inner value
        pub(crate) inner: String,

        /// Precomputed `Length` (avoids possible panicking conversions)
        pub(crate) length: Length,
    }

    impl StringOwned {
        /// Create a new [`StringOwned`], ensuring that the byte representation of
        /// the provided `str` value is shorter than `Length::max()`.
        pub fn new(s: String) -> Result<Self> { unreachable!() 



}

        /// Parse a [`String`] from UTF-8 encoded bytes.
        pub fn from_bytes(bytes: &[u8]) -> Result<Self> { unreachable!() 




}

        /// Borrow the inner `str`
        pub fn as_str(&self) -> &str { unreachable!() 

}

        /// Borrow the inner byte slice
        pub fn as_bytes(&self) -> &[u8] { unreachable!() 

}

        /// Get the [`Length`] of this [`StringOwned`]
        pub fn len(&self) -> Length { unreachable!() 

}

        /// Is this [`StringOwned`] empty?
        pub fn is_empty(&self) -> bool { unreachable!() 

}
    }

    impl AsRef<str> for StringOwned {
        fn as_ref(&self) -> &str { unreachable!() 

}
    }

    impl AsRef<[u8]> for StringOwned {
        fn as_ref(&self) -> &[u8] { unreachable!() 

}
    }

    impl AsRef<BytesRef> for StringOwned {
        fn as_ref(&self) -> &BytesRef { unreachable!() 

}
    }

    impl AsRef<StringRef> for StringOwned {
        fn as_ref(&self) -> &StringRef { unreachable!() 

}
    }

    impl Borrow<StringRef> for StringOwned {
        fn borrow(&self) -> &StringRef { unreachable!() 

}
    }

    impl Deref for StringOwned {
        type Target = StringRef;

        fn deref(&self) -> &StringRef { unreachable!() 

}
    }

    impl<'a> DecodeValue<'a> for StringOwned {
        type Error = Error;

        fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 

}
    }

    impl EncodeValue for StringOwned {
        fn value_len(&self) -> Result<Length> { unreachable!() 

}

        fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 

}
    }

    impl ToOwned for StringRef {
        type Owned = StringOwned;

        fn to_owned(&self) -> StringOwned { unreachable!() 




}
    }
}
