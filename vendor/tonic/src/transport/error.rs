use std::{error::Error as StdError, fmt};

type Source = Box<dyn StdError + Send + Sync + 'static>;

/// Error's that originate from the client or server;
pub struct Error {
    inner: ErrorImpl,
}

struct ErrorImpl {
    kind: Kind,
    source: Option<Source>,
}

#[derive(Debug)]
pub(crate) enum Kind {
    Transport,
    #[cfg(feature = "channel")]
    InvalidUri,
    #[cfg(feature = "channel")]
    InvalidUserAgent,
    #[cfg(all(feature = "_tls-any", feature = "channel"))]
    InvalidTlsConfigForUds,
}

impl Error {
    pub(crate) fn new(kind: Kind) -> Self { unreachable!() 



}

    pub(crate) fn with(mut self, source: impl Into<Source>) -> Self { unreachable!() 


}

    pub(crate) fn from_source(source: impl Into<crate::BoxError>) -> Self { unreachable!() 

}

    #[cfg(feature = "channel")]
    pub(crate) fn new_invalid_uri() -> Self { unreachable!() 

}

    #[cfg(feature = "channel")]
    pub(crate) fn new_invalid_user_agent() -> Self { unreachable!() 

}

    fn description(&self) -> &str { unreachable!() 









}
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 









}
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> { unreachable!() 




}
}
