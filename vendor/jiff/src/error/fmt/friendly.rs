use crate::{error, util::escape};

#[derive(Clone, Debug)]
pub(crate) enum Error {
    Empty,
    ExpectedColonAfterMinute,
    ExpectedIntegerAfterSign,
    ExpectedMinuteAfterHour,
    ExpectedOneMoreUnitAfterComma,
    ExpectedOneSign,
    ExpectedSecondAfterMinute,
    ExpectedUnitSuffix,
    ExpectedWhitespaceAfterComma { byte: u8 },
    ExpectedWhitespaceAfterCommaEndOfInput,
    Failed,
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
