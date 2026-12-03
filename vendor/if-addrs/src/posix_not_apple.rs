use std::io;
use std::mem;
use std::time::Duration;

use libc::{
    bind, c_int, c_void, close, recv, setsockopt, sockaddr_nl, socket, socklen_t, ssize_t, timeval,
    AF_NETLINK, NETLINK_ROUTE, SOCK_RAW, SOL_SOCKET, SO_RCVTIMEO,
};

#[repr(transparent)]
struct NetlinkSocket(c_int);

impl NetlinkSocket {
    fn new() -> io::Result<Self> { unreachable!() 



}
}

impl Drop for NetlinkSocket {
    fn drop(&mut self) { unreachable!() 

}
}

fn check_io(res: c_int) -> io::Result<c_int> { unreachable!() 





}

fn check_recv(res: ssize_t) -> io::Result<ssize_t> { unreachable!() 





}

pub struct PosixIfChangeNotifier {
    socket: NetlinkSocket,
}

impl PosixIfChangeNotifier {
    pub fn new() -> io::Result<Self> { unreachable!() 















}

    pub fn wait(&self, timeout: Option<Duration>) -> io::Result<()> { unreachable!() 







































}
}
