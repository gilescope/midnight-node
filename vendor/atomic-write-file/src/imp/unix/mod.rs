use nix::errno::Errno;
use nix::fcntl::AtFlags;
use nix::fcntl::OFlag;
use nix::fcntl::open;
use nix::fcntl::openat;
use nix::fcntl::renameat;
use nix::libc;
use nix::sys::stat::Mode;
use nix::sys::stat::fchmod;
use nix::sys::stat::fstatat;
use nix::sys::stat::mode_t;
use nix::unistd::Gid;
use nix::unistd::Uid;
use nix::unistd::UnlinkatFlags;
use nix::unistd::fchown;
use nix::unistd::fsync;
use nix::unistd::unlinkat;
use rand::Rng;
use rand::distr::Alphanumeric;
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fs::File;
use std::io::Result;
use std::os::fd::AsFd;
use std::os::fd::AsRawFd;
use std::os::fd::BorrowedFd;
use std::os::fd::OwnedFd;
use std::os::fd::RawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

#[cfg(all(target_os = "linux", feature = "unnamed-tmpfile"))]
mod linux;

#[cfg(all(target_os = "linux", feature = "unnamed-tmpfile"))]
pub(crate) use self::linux::*;

#[cfg(not(all(target_os = "linux", feature = "unnamed-tmpfile")))]
mod generic;

#[cfg(not(all(target_os = "linux", feature = "unnamed-tmpfile")))]
pub(crate) use self::generic::*;

#[derive(Copy, Clone, Debug)]
pub(crate) enum Preserve {
    No,
    Yes,
    Try,
}

impl Preserve {
    fn is_yes(&self) -> bool { unreachable!() 




}
}

#[derive(Clone, Debug)]
pub(crate) struct OpenOptions {
    pub(crate) read: bool,
    pub(crate) mode: mode_t,
    pub(crate) custom_flags: i32,
    pub(crate) preserve_mode: bool,
    pub(crate) preserve_owner: Preserve,
}

impl OpenOptions {
    pub(crate) fn new() -> Self { unreachable!() 







}
}

impl Default for OpenOptions {
    fn default() -> Self { unreachable!() 

}
}

#[repr(transparent)]
#[derive(Debug)]
pub(crate) struct Dir {
    fd: OwnedFd,
}

impl Dir {
    pub(crate) fn open<P: AsRef<Path>>(path: P) -> Result<Self> { unreachable!() 






}
}

impl AsFd for Dir {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> { unreachable!() 

}
}

impl AsRawFd for Dir {
    #[inline]
    fn as_raw_fd(&self) -> RawFd { unreachable!() 

}
}

struct RandomName {
    buf: Vec<u8>,
}

impl RandomName {
    const SUFFIX_SIZE: usize = 6;

    fn new(base_name: &OsStr) -> Self { unreachable!() 








}

    fn next(&mut self) -> &OsStr { unreachable!() 







}

    #[inline]
    fn into_os_string(self) -> OsString { unreachable!() 

}
}

fn create_temporary_file(
    dir: &Dir,
    opts: &OpenOptions,
    name: &OsStr,
) -> nix::Result<(File, OsString)> { unreachable!() 























}

fn rename_temporary_file(dir: &Dir, temporary_name: &OsStr, name: &OsStr) -> nix::Result<()> { unreachable!() 


}

fn remove_temporary_file(dir: &Dir, temporary_name: &OsStr) -> nix::Result<()> { unreachable!() 


}

fn maybe_ignore_eperm(result: nix::Result<()>, preserve: Preserve) -> nix::Result<()> { unreachable!() 













}

fn copy_file_perms<P: AsRef<Path>>(
    dir: &Dir,
    copy_from: P,
    copy_to: &File,
    opts: &OpenOptions,
) -> Result<()> { unreachable!() 


















}
