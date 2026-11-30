use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::os::unix::net::{self, SocketAddr};
use std::path::Path;
use std::{fmt, io};

use crate::io_source::IoSource;
use crate::net::UnixStream;
use crate::{event, sys, Interest, Registry, Token};

/// A non-blocking Unix domain socket server.
pub struct UnixListener {
    inner: IoSource<net::UnixListener>,
}

impl UnixListener {
    /// Creates a new `UnixListener` bound to the specified socket `path`.
    pub fn bind<P: AsRef<Path>>(path: P) -> io::Result<UnixListener> { unreachable!() 


}

    /// Creates a new `UnixListener` bound to the specified socket `address`.
    pub fn bind_addr(address: &SocketAddr) -> io::Result<UnixListener> { unreachable!() 

}

    /// Creates a new `UnixListener` from a standard `net::UnixListener`.
    ///
    /// This function is intended to be used to wrap a Unix listener from the
    /// standard library in the Mio equivalent. The conversion assumes nothing
    /// about the underlying listener; it is left up to the user to set it in
    /// non-blocking mode.
    pub fn from_std(listener: net::UnixListener) -> UnixListener { unreachable!() 



}

    /// Accepts a new incoming connection to this listener.
    ///
    /// The call is responsible for ensuring that the listening socket is in
    /// non-blocking mode.
    pub fn accept(&self) -> io::Result<(UnixStream, SocketAddr)> { unreachable!() 

}

    /// Returns the local socket address of this listener.
    pub fn local_addr(&self) -> io::Result<SocketAddr> { unreachable!() 

}

    /// Returns the value of the `SO_ERROR` option.
    pub fn take_error(&self) -> io::Result<Option<io::Error>> { unreachable!() 

}
}

impl event::Source for UnixListener {
    fn register(
        &mut self,
        registry: &Registry,
        token: Token,
        interests: Interest,
    ) -> io::Result<()> { unreachable!() 

}

    fn reregister(
        &mut self,
        registry: &Registry,
        token: Token,
        interests: Interest,
    ) -> io::Result<()> { unreachable!() 

}

    fn deregister(&mut self, registry: &Registry) -> io::Result<()> { unreachable!() 

}
}

impl fmt::Debug for UnixListener {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl IntoRawFd for UnixListener {
    fn into_raw_fd(self) -> RawFd { unreachable!() 

}
}

impl AsRawFd for UnixListener {
    fn as_raw_fd(&self) -> RawFd { unreachable!() 

}
}

impl FromRawFd for UnixListener {
    /// Converts a `RawFd` to a `UnixListener`.
    ///
    /// # Notes
    ///
    /// The caller is responsible for ensuring that the socket is in
    /// non-blocking mode.
    unsafe fn from_raw_fd(fd: RawFd) -> UnixListener { unreachable!() 

}
}

impl From<UnixListener> for net::UnixListener {
    fn from(listener: UnixListener) -> Self { unreachable!() 




}
}

impl From<UnixListener> for OwnedFd {
    fn from(unix_listener: UnixListener) -> Self { unreachable!() 

}
}

impl AsFd for UnixListener {
    fn as_fd(&self) -> BorrowedFd<'_> { unreachable!() 

}
}

impl From<OwnedFd> for UnixListener {
    fn from(fd: OwnedFd) -> Self { unreachable!() 

}
}
