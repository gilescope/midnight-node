use crate::{error, util::escape};

#[derive(Clone, Debug)]
pub(crate) enum Error {
    EndOfInputAnnotation,
    EndOfInputAnnotationClose,
    EndOfInputAnnotationKey,
    EndOfInputAnnotationSeparator,
    EndOfInputAnnotationValue,
    EndOfInputTzAnnotationClose,
    UnexpectedByteAnnotation { byte: u8 },
    UnexpectedByteAnnotationClose { byte: u8 },
    UnexpectedByteAnnotationKey { byte: u8 },
    UnexpectedByteAnnotationValue { byte: u8 },
    UnexpectedByteAnnotationSeparator { byte: u8 },
    UnexpectedByteTzAnnotationClose { byte: u8 },
    UnexpectedSlashAnnotationSeparator,
    UnsupportedAnnotationCritical,
}

impl error::IntoError for Error {
    fn into_error(self) -> error::Error { unreachable!() 

}
}

impl From<Error> for error::Error {
    #[cold]
    #[inline(never)]
    fn from(err: Error) -> error::Error { unreachable!() 

}
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 












































































}
}
