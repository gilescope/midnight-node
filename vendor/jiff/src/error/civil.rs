use crate::error;

#[derive(Clone, Debug)]
pub(crate) enum Error {
    FailedAddDays,
    FailedAddDurationOverflowing,
    FailedAddSpanDate,
    FailedAddSpanOverflowing,
    FailedAddSpanTime,
    IllegalTimeWithMicrosecond,
    IllegalTimeWithMillisecond,
    IllegalTimeWithNanosecond,
    OverflowDaysDuration,
    OverflowTimeNanoseconds,
}

impl From<Error> for error::Error {
    #[cold]
    #[inline(never)]
    fn from(err: Error) -> error::Error { unreachable!() 

}
}

impl error::IntoError for Error {
    fn into_error(self) -> error::Error { unreachable!() 

}
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 
































}
}
