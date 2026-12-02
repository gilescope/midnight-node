use crate::imp::unix::Dir;
use crate::imp::unix::OpenOptions;
use crate::imp::unix::copy_file_perms;
use crate::imp::unix::create_temporary_file;
use crate::imp::unix::remove_temporary_file;
use crate::imp::unix::rename_temporary_file;
use nix::errno::Errno;
use std::ffi::OsString;
use std::fs::File;
use std::io::Result;
use std::path::Path;

#[derive(Debug)]
pub(crate) struct TemporaryFile {
    pub(crate) dir: Dir,
    pub(crate) file: File,
    pub(crate) name: OsString,
    pub(crate) temporary_name: OsString,
}

impl TemporaryFile {
    pub(crate) fn open(opts: &OpenOptions, path: &Path) -> Result<Self> { unreachable!() 





















}

    pub(crate) fn rename_file(&self) -> Result<()> { unreachable!() 


}

    pub(crate) fn remove_file(&self) -> Result<()> { unreachable!() 


}

    #[inline]
    pub(crate) fn directory(&self) -> Option<&Dir> { unreachable!() 

}
}
