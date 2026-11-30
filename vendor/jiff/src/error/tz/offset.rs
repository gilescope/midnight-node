use crate::{
    error,
    tz::{Offset, TimeZone},
};

#[derive(Clone, Debug)]
pub(crate) enum Error {
    ConvertDateTimeToTimestamp {
        offset: Offset,
    },
    OverflowAddSignedDuration,
    OverflowSignedDuration,
    ResolveRejectFold {
        given: Offset,
        before: Offset,
        after: Offset,
        tz: TimeZone,
    },
    ResolveRejectGap {
        given: Offset,
        before: Offset,
        after: Offset,
        tz: TimeZone,
    },
    ResolveRejectUnambiguous {
        given: Offset,
        offset: Offset,
        tz: TimeZone,
    },
    RoundOverflow,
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
