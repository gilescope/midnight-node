use std::ffi::{OsStr, OsString};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::io::BorrowedFd;
use std::path::Path;

use rustix::fs as rfs;

#[cfg(not(target_os = "macos"))]
pub const ENOATTR: i32 = rustix::io::Errno::NODATA.raw_os_error();

#[cfg(target_os = "macos")]
pub const ENOATTR: i32 = rustix::io::Errno::NOATTR.raw_os_error();

pub const ERANGE: i32 = rustix::io::Errno::RANGE.raw_os_error();

/// An iterator over a set of extended attributes names.
#[derive(Default, Clone)]
pub struct XAttrs {
    data: Box<[u8]>,
    offset: usize,
}

// Yes, I could avoid these allocations on linux/macos. However, if we ever want to be freebsd
// compatible, we need to be able to prepend the namespace to the extended attribute names.
// Furthermore, borrowing makes the API messy.
impl Iterator for XAttrs {
    type Item = OsString;
    fn next(&mut self) -> Option<OsString> { unreachable!() 









}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 





}
}

/// A macro to abstract away some of the boilerplate when calling `allocate_loop` with rustix
/// functions. Unfortunately, we can't write this as a helper function because I need to call
/// generic rustix function with two different types.
macro_rules! allocate_loop {
    (|$buf:ident| $($e:tt)*) => {
        crate::util::allocate_loop(
            |$buf| Ok($($e)*?.0),
            || {
                let $buf: &mut [u8] = &mut [];
                Ok($($e)*?)
            },
        )
    };
}

pub fn get_fd(fd: BorrowedFd<'_>, name: &OsStr) -> io::Result<Vec<u8>> { unreachable!() 

}

pub fn set_fd(fd: BorrowedFd<'_>, name: &OsStr, value: &[u8]) -> io::Result<()> { unreachable!() 


}

pub fn remove_fd(fd: BorrowedFd<'_>, name: &OsStr) -> io::Result<()> { unreachable!() 


}

pub fn list_fd(fd: BorrowedFd<'_>) -> io::Result<XAttrs> { unreachable!() 





}

pub fn get_path(path: &Path, name: &OsStr, deref: bool) -> io::Result<Vec<u8>> { unreachable!() 





}

pub fn set_path(path: &Path, name: &OsStr, value: &[u8], deref: bool) -> io::Result<()> { unreachable!() 



}

pub fn remove_path(path: &Path, name: &OsStr, deref: bool) -> io::Result<()> { unreachable!() 






}

pub fn list_path(path: &Path, deref: bool) -> io::Result<XAttrs> { unreachable!() 









}
