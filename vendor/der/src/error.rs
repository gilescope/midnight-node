//! Error types.

pub use core::str::Utf8Error;

use crate::{Length, Tag};
use core::{convert::Infallible, fmt, num::TryFromIntError};

#[cfg(feature = "oid")]
use crate::asn1::ObjectIdentifier;

#[cfg(feature = "pem")]
use crate::pem;

#[cfg(doc)]
use crate::{Reader, Writer};

/// Result type.
pub type Result<T> = core::result::Result<T, Error>;

/// Error type.
///
/// ## Example
/// ```
/// use der::{Decode, ErrorKind, Reader};
///
/// struct MyDecodable;
///
/// impl<'a> Decode<'a> for MyDecodable {
///     type Error = der::Error;
///
///     fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Self, der::Error> {
///         Err(reader.error(ErrorKind::OidMalformed))
///     }
/// }
/// ```
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Error {
    /// Kind of error.
    kind: ErrorKind,

    /// Position inside of message where error occurred.
    position: Option<Length>,
}

impl Error {
    /// Create a new [`Error`].
    #[must_use]
    pub const fn new(kind: ErrorKind, position: Length) -> Error {
        Error {
            kind,
            position: Some(position),
        }
    }
    /// Create a new [`Error`], without known position.
    pub(crate) const fn from_kind(kind: ErrorKind) -> Error {
        Error {
            kind,
            position: None,
        }
    }

    /// Create a new [`ErrorKind::Incomplete`] for the given length.
    ///
    /// Computes the expected len as being one greater than `actual_len`.
    #[must_use]
    pub fn incomplete(actual_len: Length) -> Self { unreachable!() 








}

    /// Get the [`ErrorKind`] which occurred.
    #[must_use]
    pub fn kind(self) -> ErrorKind { unreachable!() 

}

    /// Get the position inside of the message where the error occurred.
    #[must_use]
    pub fn position(self) -> Option<Length> { unreachable!() 

}

    /// For errors occurring inside of a nested message, extend the position
    /// count by the location where the nested message occurs.
    pub(crate) fn nested(self, nested_position: Length) -> Self { unreachable!() 







}
}

impl core::error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 







}
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Error { unreachable!() 

}
}

impl From<Infallible> for Error {
    fn from(_: Infallible) -> Error { unreachable!() 

}
}

impl From<TryFromIntError> for Error {
    fn from(_: TryFromIntError) -> Error { unreachable!() 




}
}

impl From<Utf8Error> for Error {
    fn from(err: Utf8Error) -> Error { unreachable!() 




}
}

#[cfg(feature = "alloc")]
impl From<alloc::string::FromUtf8Error> for Error {
    fn from(err: alloc::string::FromUtf8Error) -> Error { unreachable!() 

}
}

#[cfg(feature = "oid")]
impl From<const_oid::Error> for Error {
    fn from(_: const_oid::Error) -> Error { unreachable!() 

}
}

#[cfg(feature = "pem")]
impl From<pem::Error> for Error {
    fn from(err: pem::Error) -> Error { unreachable!() 

}
}

#[cfg(feature = "std")]
impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Error { unreachable!() 






}
}

#[cfg(feature = "time")]
impl From<time::error::ComponentRange> for Error {
    fn from(_: time::error::ComponentRange) -> Error { unreachable!() 

}
}

/// Error type.
///
/// # Example
/// ```
/// use der::{asn1::OctetStringRef, Decode, ErrorKind};
///
/// let err = <&OctetStringRef>::from_der(&[0x04, 0x80, 0x00]).unwrap_err();
///
/// assert_eq!(err.kind(), ErrorKind::IndefiniteLength);
/// ```
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// Date-and-time related errors.
    DateTime,

    /// Invalid encoding rules.
    EncodingRules,

    /// This error indicates a previous DER parsing operation resulted in
    /// an error and tainted the state of a [`Reader`] or [`Writer`].
    ///
    /// Once this occurs, the overall operation has failed and cannot be
    /// subsequently resumed.
    Failed,

    /// File not found error.
    #[cfg(feature = "std")]
    FileNotFound,

    /// Message is incomplete and does not contain all of the expected data.
    Incomplete {
        /// Expected message length.
        ///
        /// Note that this length represents a *minimum* lower bound on how
        /// much additional data is needed to continue parsing the message.
        ///
        /// It's possible upon subsequent message parsing that the parser will
        /// discover even more data is needed.
        expected_len: Length,

        /// Actual length of the message buffer currently being processed.
        actual_len: Length,
    },

    /// I/O errors.
    #[cfg(feature = "std")]
    Io(std::io::ErrorKind),

    /// Indefinite length invalid (disallowed in DER or malformed when decoding BER)
    IndefiniteLength,

    /// Incorrect length for a given field.
    Length {
        /// Tag of the value being decoded.
        tag: Tag,
    },

    /// Too many nested productions (i.e. TLV-in-TLV) encountered.
    NestingDepth,

    /// Message is not canonically encoded.
    Noncanonical {
        /// Tag of the value which is not canonically encoded.
        tag: Tag,
    },

    /// OID is improperly encoded.
    OidMalformed,

    /// Unknown OID.
    ///
    /// This error is intended to be used by libraries which parse DER-based
    /// formats which encounter unknown or unsupported OID libraries.
    ///
    /// It enables passing back the OID value to the caller, which allows them
    /// to determine which OID(s) are causing the error (and then potentially
    /// contribute upstream support for algorithms they care about).
    #[cfg(feature = "oid")]
    OidUnknown {
        /// OID value that was unrecognized by a parser for a DER-based format.
        oid: ObjectIdentifier,
    },

    /// `SET` cannot contain duplicates.
    // TODO(tarcieri): remove this in the next breaking release
    #[deprecated(
        since = "0.8.1",
        note = "per X.680, 27.3 NOTE 3 duplicates are allowed"
    )]
    SetDuplicate,

    /// `SET` ordering error: items not in canonical order.
    SetOrdering,

    /// Integer overflow occurred (library bug!).
    Overflow,

    /// Message is longer than this library's internal limits support.
    Overlength,

    /// PEM encoding errors.
    #[cfg(feature = "pem")]
    Pem(pem::Error),

    /// Permission denied reading file.
    #[cfg(feature = "std")]
    PermissionDenied,

    /// Reader does not support the requested operation.
    Reader,

    /// Unknown tag mode.
    TagModeUnknown,

    /// Invalid tag number.
    ///
    /// The "tag number" is the lower 5-bits of a tag's octet.
    /// This error occurs in the case that all 5-bits are set to `1`,
    /// which indicates a multi-byte tag which is unsupported by this library.
    TagNumberInvalid,

    /// Unexpected tag.
    TagUnexpected {
        /// Tag the decoder was expecting (if there is a single such tag).
        ///
        /// `None` if multiple tags are expected/allowed, but the `actual` tag
        /// does not match any of them.
        expected: Option<Tag>,

        /// Actual tag encountered in the message.
        actual: Tag,
    },

    /// Unknown/unsupported tag.
    TagUnknown {
        /// Raw byte value of the tag.
        byte: u8,
    },

    /// Undecoded trailing data at end of message.
    TrailingData {
        /// Length of the decoded data.
        decoded: Length,

        /// Total length of the remaining data left in the buffer.
        remaining: Length,
    },

    /// UTF-8 errors.
    Utf8(Utf8Error),

    /// Unexpected value.
    Value {
        /// Tag of the unexpected value.
        tag: Tag,
    },
}

impl ErrorKind {
    /// Annotate an [`ErrorKind`] with context about where it occurred,
    /// returning an error.
    #[must_use]
    pub fn at(self, position: Length) -> Error { unreachable!() 

}

    /// Convert to an error, omitting position information.
    #[must_use]
    pub fn to_error(self) -> Error { unreachable!() 

}
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 



























































}
}
