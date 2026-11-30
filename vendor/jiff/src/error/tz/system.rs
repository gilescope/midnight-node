#[cfg(not(feature = "tz-system"))]
pub(crate) use self::disabled::*;
#[cfg(feature = "tz-system")]
pub(crate) use self::enabled::*;

#[cfg(not(feature = "tz-system"))]
mod disabled {
    #[derive(Clone, Debug)]
    pub(crate) enum Error {}

    impl core::fmt::Display for Error {
        fn fmt(&self, _: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 

}
    }
}

#[cfg(feature = "tz-system")]
mod enabled {
    use crate::error;

    #[derive(Clone, Debug)]
    pub(crate) enum Error {
        FailedEnvTz,
        FailedEnvTzAsTzif,
        FailedPosixTzAndUtf8,
        FailedSystemTimeZone,
        FailedUnnamedTzifInvalid,
        FailedUnnamedTzifRead,
        #[cfg(windows)]
        WindowsMissingIanaMapping,
        #[cfg(windows)]
        WindowsTimeZoneKeyName,
        #[cfg(windows)]
        WindowsUtf16DecodeInvalid,
        #[cfg(windows)]
        WindowsUtf16DecodeNul,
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
}
