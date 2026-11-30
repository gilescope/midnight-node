use crate::{error, util::escape::Byte};

#[derive(Clone, Debug)]
pub(crate) enum RoundingIncrementError {
    ForDateTime,
    ForOffset,
    ForSignedDuration,
    ForSpan,
    ForTime,
    ForTimestamp,
}

impl From<RoundingIncrementError> for error::Error {
    #[cold]
    #[inline(never)]
    fn from(err: RoundingIncrementError) -> error::Error { unreachable!() 

}
}

impl error::IntoError for RoundingIncrementError {
    fn into_error(self) -> error::Error { unreachable!() 

}
}

impl core::fmt::Display for RoundingIncrementError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 












}
}

#[derive(Clone, Debug)]
pub(crate) enum ParseIntError {
    NoDigitsFound,
    InvalidDigit(u8),
    TooBig,
}

impl From<ParseIntError> for error::Error {
    #[cold]
    #[inline(never)]
    fn from(err: ParseIntError) -> error::Error { unreachable!() 

}
}

impl error::IntoError for ParseIntError {
    fn into_error(self) -> error::Error { unreachable!() 

}
}

impl core::fmt::Display for ParseIntError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 











}
}

#[derive(Clone, Debug)]
pub(crate) enum ParseFractionError {
    NoDigitsFound,
    TooManyDigits,
    InvalidDigit(u8),
    TooBig,
}

impl ParseFractionError {
    pub(crate) const MAX_PRECISION: usize = 9;
}

impl From<ParseFractionError> for error::Error {
    #[cold]
    #[inline(never)]
    fn from(err: ParseFractionError) -> error::Error { unreachable!() 

}
}

impl error::IntoError for ParseFractionError {
    fn into_error(self) -> error::Error { unreachable!() 

}
}

impl core::fmt::Display for ParseFractionError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 
























}
}

#[derive(Clone, Debug)]
pub(crate) struct OsStrUtf8Error {
    #[cfg(feature = "std")]
    value: alloc::boxed::Box<std::ffi::OsStr>,
}

#[cfg(feature = "std")]
impl From<&std::ffi::OsStr> for OsStrUtf8Error {
    #[cold]
    #[inline(never)]
    fn from(value: &std::ffi::OsStr) -> OsStrUtf8Error { unreachable!() 

}
}

impl From<OsStrUtf8Error> for error::Error {
    #[cold]
    #[inline(never)]
    fn from(err: OsStrUtf8Error) -> error::Error { unreachable!() 

}
}

impl error::IntoError for OsStrUtf8Error {
    fn into_error(self) -> error::Error { unreachable!() 

}
}

impl core::fmt::Display for OsStrUtf8Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 












}
}
