use std::ffi::OsString;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};

use crate::rt;

pub struct ReadDir {
    inner: Option<std::fs::ReadDir>,
}

pub struct DirEntry {
    pub path: PathBuf,
    pub file_name: OsString,
    pub metadata: Metadata,
}

// Filesystem operations are generally not capable of being non-blocking
// so Tokio and async-std don't bother; they just send the work to a blocking thread pool.
//
// We save on code duplication here by just implementing the same strategy ourselves
// using the runtime's `spawn_blocking()` primitive.

pub async fn read<P: AsRef<Path>>(path: P) -> io::Result<Vec<u8>> {
    let path = PathBuf::from(path.as_ref());
    rt::spawn_blocking(move || std::fs::read(path)).await
}

pub async fn read_to_string<P: AsRef<Path>>(path: P) -> io::Result<String> { unreachable!() 


}

pub async fn create_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> { unreachable!() 


}

pub async fn remove_file<P: AsRef<Path>>(path: P) -> io::Result<()> { unreachable!() 


}

pub async fn remove_dir<P: AsRef<Path>>(path: P) -> io::Result<()> { unreachable!() 


}

pub async fn remove_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> { unreachable!() 


}

pub async fn read_dir(path: PathBuf) -> io::Result<ReadDir> { unreachable!() 





}

impl ReadDir {
    pub async fn next(&mut self) -> io::Result<Option<DirEntry>> { unreachable!() 































}
}
