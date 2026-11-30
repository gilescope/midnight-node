use crate::{error, Unit};

#[derive(Clone, Debug)]
pub(crate) enum Error {
    ConversionToSecondsFailed { unit: Unit },
    EmptyDuration,
    FailedValueSet { unit: Unit },
    InvalidFraction,
    InvalidFractionNanos,
    MissingFractionalDigits,
    NotAllowedCalendarUnit { unit: Unit },
    NotAllowedFractionalUnit { found: Unit },
    NotAllowedNegative,
    OutOfOrderHMS { found: Unit },
    OutOfOrderUnits { found: Unit, previous: Unit },
    OverflowForUnit { unit: Unit },
    OverflowForUnitFractional { unit: Unit },
    SignedOverflowForUnit { unit: Unit },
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
