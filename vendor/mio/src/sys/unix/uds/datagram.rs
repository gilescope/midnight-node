use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::net::{self, SocketAddr};

use crate::sys::unix::net::new_socket;
use crate::sys::unix::uds::unix_addr;

pub(crate) fn bind_addr(address: &SocketAddr) -> io::Result<net::UnixDatagram> { unreachable!() 







}

pub(crate) fn unbound() -> io::Result<net::UnixDatagram> { unreachable!() 


}

pub(crate) fn pair() -> io::Result<(net::UnixDatagram, net::UnixDatagram)> { unreachable!() 

}
