use crate::{error, util::escape};

pub(crate) mod friendly;
pub(crate) mod offset;
pub(crate) mod rfc2822;
pub(crate) mod rfc9557;
pub(crate) mod strtime;
pub(crate) mod temporal;
pub(crate) mod util;

#[derive(Clone, Debug)]
pub(crate) enum Error {
    HybridDurationEmpty,
    HybridDurationPrefix {
        sign: u8,
    },
    IntoFull {
        #[cfg(feature = "alloc")]
        value: alloc::boxed::Box<str>,
        #[cfg(feature = "alloc")]
        unparsed: alloc::boxed::Box<[u8]>,
    },
    StdFmtWriteAdapter,
}

impl Error {
    pub(crate) fn into_full_error(
        _value: &dyn core::fmt::Display,
        _unparsed: &[u8],
    ) -> Error { unreachable!() 






}
}

impl error::IntoError for Error {
    fn into_error(self) -> error::Error { unreachable!() 

}
}

impl From<Error> for error::Error {
    #[cold]
    #[inline(never)]
    fn from(err: Error) -> error::Error {
        error::ErrorKind::Fmt(err).into()
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 






























}
}
