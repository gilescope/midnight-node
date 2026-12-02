use core::{fmt, str};
use crate::data::{Tag, Type};

#[cfg(feature = "alloc")]
use alloc::string::ToString;

#[cfg(feature = "alloc")]
use alloc::boxed::Box;

/// Decoding error.
#[derive(Debug)]
pub struct Error {
    err: ErrorImpl,
    pos: Option<usize>,
    #[cfg(not(feature = "alloc"))]
    msg: &'static str,
    #[cfg(feature = "alloc")]
    msg: alloc::string::String
}

impl Error {
    /// The end of the input bytes has been reached.
    pub fn end_of_input() -> Self { unreachable!() 





}

    /// A type error.
    pub fn type_mismatch(ty: Type) -> Self { unreachable!() 





}

    /// A tag error.
    pub fn tag_mismatch(tg: Tag) -> Self { unreachable!() 





}

    /// Construct an error with a generic message.
    ///
    /// With feature `"alloc"` any type `T: Display` is accepted which allows
    /// formatted strings. Otherwise only a `&'static str` can be used as a
    /// message.
    #[cfg(not(feature = "alloc"))]
    pub fn message(msg: &'static str) -> Self { unreachable!() 





}

    /// Construct an error with a generic message.
    ///
    /// With feature `"alloc"` any type `T: Display` is accepted which allows
    /// formatted strings. Otherwise only a `&'static str` can be used as a
    /// message.
    #[cfg(feature = "alloc")]
    pub fn message<T: fmt::Display>(msg: T) -> Self { unreachable!() 





}

    /// A custom error.
    ///
    /// *Requires feature* `"alloc"`.
    #[cfg(feature = "alloc")]
    pub fn custom<T: core::error::Error + Send + Sync + 'static>(err: T) -> Self { unreachable!() 





}

    /// An unknown enum variant (denoted by the given index) was encountered.
    #[doc(hidden)]
    pub fn unknown_variant(idx: i64) -> Self { unreachable!() 





}

    /// A value, expected at the given index, was missing.
    #[doc(hidden)]
    pub fn missing_value(idx: i64) -> Self { unreachable!() 





}

    pub(crate) fn invalid_char(item: u32) -> Self { unreachable!() 





}

    pub(crate) fn utf8(err: str::Utf8Error) -> Self { unreachable!() 





}

    pub(crate) fn overflow(item: u64) -> Self { unreachable!() 





}

    /// Set the decoding position where the error happened.
    pub fn at(mut self, pos: usize) -> Self { unreachable!() 


}

    /// Add a message to this error value.
    ///
    /// With feature `"alloc"` any type `T: Display` is accepted which allows
    /// formatted strings. Otherwise only a `&'static str` can be used as a
    /// message.
    #[cfg(not(feature = "alloc"))]
    pub fn with_message(mut self, msg: &'static str) -> Self { unreachable!() 


}

    /// Add a message to this error value.
    ///
    /// With feature `"alloc"` any type `T: Display` is accepted which allows
    /// formatted strings. Otherwise only a `&'static str` can be used as a
    /// message.
    #[cfg(feature = "alloc")]
    pub fn with_message<T: fmt::Display>(mut self, msg: T) -> Self { unreachable!() 


}

    pub fn is_end_of_input(&self) -> bool { unreachable!() 

}

    pub fn is_type_mismatch(&self) -> bool { unreachable!() 

}

    pub fn is_tag_mismatch(&self) -> bool { unreachable!() 

}

    pub fn is_message(&self) -> bool { unreachable!() 

}

    /// Byte index of the input at which the error occurred.
    pub fn position(&self) -> Option<usize> { unreachable!() 

}

    #[cfg(feature = "alloc")]
    pub fn is_custom(&self) -> bool { unreachable!() 

}

    #[doc(hidden)]
    pub fn is_unknown_variant(&self) -> bool { unreachable!() 

}

    #[doc(hidden)]
    pub fn is_missing_value(&self) -> bool { unreachable!() 

}
}

/// Internal error representation.
#[derive(Debug)]
enum ErrorImpl {
    /// Decoding has (unexpectedly) reached the end of the input slice.
    EndOfInput,
    /// Data item to decode is not a valid `char`.
    InvalidChar(u32),
    /// Decoding a string failed because it is invalid UTF-8.
    Utf8(str::Utf8Error),
    /// A numeric value exceeds its value range.
    Overflow(u64),
    /// An unexpected type was encountered.
    TypeMismatch(Type),
    /// An unexpected tag was encountered.
    TagMismatch(Tag),
    /// An unknown enum variant was encountered.
    UnknownVariant(i64),
    /// A value was missing at the specified index.
    MissingValue(i64),
    /// Generic error message.
    Message,
    /// Custom error.
    #[cfg(feature = "alloc")]
    Custom(Box<dyn core::error::Error + Send + Sync>)
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

















































































}
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> { unreachable!() 














}
}
