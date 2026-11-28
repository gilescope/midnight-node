use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Error {
    /// Returned when `local_ip` is unable to find the system's local IP address
    /// in the collection of network interfaces
    LocalIpAddressNotFound,
    /// Returned when an error occurs in the strategy level.
    /// The error message may include any internal strategy error if available
    StrategyError(String),
    /// Returned when the current platform is not yet supported
    PlatformNotSupported(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 














}
}

impl std::error::Error for Error {}
