use crate::AtomicWriteFile;
use std::os::fd::AsFd;
use std::os::fd::AsRawFd;
use std::os::fd::BorrowedFd;
use std::os::fd::RawFd;

impl AsFd for AtomicWriteFile {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> { unreachable!() 

}
}

impl AsRawFd for AtomicWriteFile {
    #[inline]
    fn as_raw_fd(&self) -> RawFd { unreachable!() 

}
}
