use base64::Engine as _;
use bytes::Bytes;
use http::header::HeaderValue;
use std::error::Error;
use std::fmt;
use std::hash::Hash;

/// A possible error when converting a `MetadataValue` from a string or byte
/// slice.
#[derive(Debug, Hash)]
pub struct InvalidMetadataValue {
    _priv: (),
}

mod value_encoding {
    use super::InvalidMetadataValueBytes;
    use bytes::Bytes;
    use http::header::HeaderValue;
    use std::fmt;

    pub trait Sealed {
        #[doc(hidden)]
        fn is_empty(value: &[u8]) -> bool;

        #[doc(hidden)]
        fn from_bytes(value: &[u8]) -> Result<HeaderValue, InvalidMetadataValueBytes>;

        #[doc(hidden)]
        fn from_shared(value: Bytes) -> Result<HeaderValue, InvalidMetadataValueBytes>;

        #[doc(hidden)]
        fn from_static(value: &'static str) -> HeaderValue;

        #[doc(hidden)]
        fn decode(value: &[u8]) -> Result<Bytes, InvalidMetadataValueBytes>;

        #[doc(hidden)]
        fn equals(a: &HeaderValue, b: &[u8]) -> bool;

        #[doc(hidden)]
        fn values_equal(a: &HeaderValue, b: &HeaderValue) -> bool;

        #[doc(hidden)]
        fn fmt(value: &HeaderValue, f: &mut fmt::Formatter<'_>) -> fmt::Result;
    }
}

pub trait ValueEncoding: Clone + Eq + PartialEq + Hash + self::value_encoding::Sealed {
    /// Returns true if the provided key is valid for this ValueEncoding type.
    /// For example, `Ascii::is_valid_key("a") == true`,
    /// `Ascii::is_valid_key("a-bin") == false`.
    fn is_valid_key(key: &str) -> bool;
}

/// gRPC metadata values can be either ASCII strings or binary. Note that only
/// visible ASCII characters (32-127) are permitted.
/// This type should never be instantiated -- in fact, it's impossible
/// to, because there's no variants to instantiate. Instead, it's just used as
/// a type parameter for [`MetadataKey`] and [`MetadataValue`].
///
/// [`MetadataKey`]: struct.MetadataKey.html
/// [`MetadataValue`]: struct.MetadataValue.html
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum Ascii {}

/// gRPC metadata values can be either ASCII strings or binary.
/// This type should never be instantiated -- in fact, it's impossible
/// to, because there's no variants to instantiate. Instead, it's just used as
/// a type parameter for [`MetadataKey`] and [`MetadataValue`].
///
/// [`MetadataKey`]: struct.MetadataKey.html
/// [`MetadataValue`]: struct.MetadataValue.html
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum Binary {}

// ===== impl ValueEncoding =====

impl self::value_encoding::Sealed for Ascii {
    fn is_empty(value: &[u8]) -> bool { unreachable!() 

}

    fn from_bytes(value: &[u8]) -> Result<HeaderValue, InvalidMetadataValueBytes> { unreachable!() 

}

    fn from_shared(value: Bytes) -> Result<HeaderValue, InvalidMetadataValueBytes> { unreachable!() 

}

    fn from_static(value: &'static str) -> HeaderValue { unreachable!() 

}

    fn decode(value: &[u8]) -> Result<Bytes, InvalidMetadataValueBytes> { unreachable!() 

}

    fn equals(a: &HeaderValue, b: &[u8]) -> bool { unreachable!() 

}

    fn values_equal(a: &HeaderValue, b: &HeaderValue) -> bool { unreachable!() 

}

    fn fmt(value: &HeaderValue, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl ValueEncoding for Ascii {
    fn is_valid_key(key: &str) -> bool { unreachable!() 

}
}

impl self::value_encoding::Sealed for Binary {
    fn is_empty(value: &[u8]) -> bool { unreachable!() 






}

    fn from_bytes(value: &[u8]) -> Result<HeaderValue, InvalidMetadataValueBytes> { unreachable!() 



}

    fn from_shared(value: Bytes) -> Result<HeaderValue, InvalidMetadataValueBytes> { unreachable!() 

}

    fn from_static(value: &'static str) -> HeaderValue { unreachable!() 








}

    fn decode(value: &[u8]) -> Result<Bytes, InvalidMetadataValueBytes> { unreachable!() 




}

    fn equals(a: &HeaderValue, b: &[u8]) -> bool { unreachable!() 





}

    fn values_equal(a: &HeaderValue, b: &HeaderValue) -> bool { unreachable!() 





}

    fn fmt(value: &HeaderValue, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 





}
}

impl ValueEncoding for Binary {
    fn is_valid_key(key: &str) -> bool { unreachable!() 

}
}

// ===== impl InvalidMetadataValue =====

impl InvalidMetadataValue {
    pub(crate) fn new() -> Self { unreachable!() 

}
}

impl fmt::Display for InvalidMetadataValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl Error for InvalidMetadataValue {}

/// A possible error when converting a `MetadataValue` from a string or byte
/// slice.
#[derive(Debug, Hash)]
pub struct InvalidMetadataValueBytes(InvalidMetadataValue);

// ===== impl InvalidMetadataValueBytes =====

impl InvalidMetadataValueBytes {
    pub(crate) fn new() -> Self { unreachable!() 

}
}

impl fmt::Display for InvalidMetadataValueBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl Error for InvalidMetadataValueBytes {}
