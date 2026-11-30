use crate::{error, util::escape};

#[derive(Clone, Debug)]
pub(crate) enum Error {
    ColonAfterHours,
    EndOfInput,
    EndOfInputHour,
    EndOfInputMinute,
    EndOfInputNumeric,
    EndOfInputSecond,
    InvalidHours,
    InvalidMinutes,
    InvalidSeconds,
    InvalidSecondsFractional,
    InvalidSign,
    InvalidSignPlusOrMinus,
    MissingMinuteAfterHour,
    MissingSecondAfterMinute,
    NoColonAfterHours,
    ParseHours,
    ParseMinutes,
    ParseSeconds,
    PrecisionLoss,
    SeparatorAfterHours,
    SeparatorAfterMinutes,
    SubminutePrecisionNotEnabled,
    SubsecondPrecisionNotEnabled,
    UnexpectedLetterOffsetNoZulu(u8),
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
