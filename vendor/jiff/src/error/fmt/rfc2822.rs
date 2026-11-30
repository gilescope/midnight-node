use crate::{civil::Weekday, error, util::escape};

#[derive(Clone, Debug)]
pub(crate) enum Error {
    CommentClosingParenWithoutOpen,
    CommentOpeningParenWithoutClose,
    CommentTooManyNestedParens,
    EndOfInputDay,
    Empty,
    EmptyAfterWhitespace,
    EndOfInputComma,
    EndOfInputHour,
    EndOfInputMinute,
    EndOfInputMonth,
    EndOfInputOffset,
    EndOfInputSecond,
    EndOfInputTimeSeparator,
    FailedTimestamp,
    FailedZoned,
    InconsistentWeekday { parsed: Weekday, from_date: Weekday },
    InvalidDate,
    InvalidMonth,
    InvalidObsoleteOffset,
    InvalidWeekday { got_non_digit: u8 },
    NegativeYear,
    ParseDay,
    ParseHour,
    ParseMinute,
    ParseOffsetHour,
    ParseOffsetMinute,
    ParseSecond,
    ParseYear,
    TooShortMonth { len: u8 },
    TooShortOffset,
    TooShortWeekday { got_non_digit: u8, len: u8 },
    TooShortYear { len: u8 },
    UnexpectedByteComma { byte: u8 },
    UnexpectedByteTimeSeparator { byte: u8 },
    WhitespaceAfterDay,
    WhitespaceAfterMonth,
    WhitespaceAfterTime,
    WhitespaceAfterTimeForObsoleteOffset,
    WhitespaceAfterYear,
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
