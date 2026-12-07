use core::fmt;

use crate::error_kind::ErrorKind;
#[cfg(not(feature = "std"))]
use crate::strings::ErrString;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "with-serde", derive(Serialize, Deserialize))]
/// This crate's error type.
pub struct Error {
    kind: ErrorKind,
}

impl Error {
    /// Constructs a new [`Error`] with kind [`ErrorKind::Other`].
    ///
    /// [`Error`]: struct.Error.html
    /// [`ErrorKind::Other`]: enum.ErrorKind.html#variant.Other
    pub fn new<S>(message: S) -> Error
    where
        S: AsRef<str>,
    { unreachable!() 









}

    /// Returns the [`ErrorKind`].
    ///
    /// [`ErrorKind`]: enum.ErrorKind.html
    pub fn kind(&self) -> &ErrorKind { unreachable!() 

}
}

impl Error {
    pub(crate) fn capacity(len: usize, cap: usize) -> Error { unreachable!() 



}

    









    pub(crate) fn parse_locale<S>(input: S) -> Error
    where
        S: AsRef<str>,
    { unreachable!() 









}

    pub(crate) fn parse_number<S>(input: S) -> Error
    where
        S: AsRef<str>,
    { unreachable!() 









}

    













    









    








}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Error { unreachable!() 

}
}

#[cfg(feature = "std")]
mod standard {
    use super::*;

    impl std::error::Error for Error {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { unreachable!() 

}
    }
}
