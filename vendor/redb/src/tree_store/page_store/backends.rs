use crate::StorageBackend;
use std::io;
use std::io::Error;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Debug)]
pub(crate) struct ReadOnlyBackend {
    inner: Box<dyn StorageBackend>,
}

impl ReadOnlyBackend {
    pub fn new(inner: Box<dyn StorageBackend>) -> Self { unreachable!() 

}
}

impl StorageBackend for ReadOnlyBackend {
    fn len(&self) -> Result<u64, Error> { unreachable!() 

}

    fn read(&self, offset: u64, out: &mut [u8]) -> Result<(), Error> { unreachable!() 

}

    fn set_len(&self, _len: u64) -> Result<(), Error> { unreachable!() 

}

    fn sync_data(&self) -> Result<(), Error> { unreachable!() 

}

    fn write(&self, _offset: u64, _data: &[u8]) -> Result<(), Error> { unreachable!() 

}

    fn close(&self) -> Result<(), Error> { unreachable!() 

}
}

/// Acts as temporal in-memory database storage.
#[derive(Debug, Default)]
pub struct InMemoryBackend(RwLock<Vec<u8>>);

impl InMemoryBackend {
    fn out_of_range() -> io::Error { unreachable!() 

}
}

impl InMemoryBackend {
    /// Creates a new, empty memory backend.
    pub fn new() -> Self { unreachable!() 

}

    /// Gets a read guard for this backend.
    fn read(&self) -> RwLockReadGuard<'_, Vec<u8>> { unreachable!() 

}

    /// Gets a write guard for this backend.
    fn write(&self) -> RwLockWriteGuard<'_, Vec<u8>> { unreachable!() 

}
}

impl StorageBackend for InMemoryBackend {
    fn len(&self) -> Result<u64, io::Error> { unreachable!() 

}

    fn read(&self, offset: u64, out: &mut [u8]) -> Result<(), io::Error> { unreachable!() 








}

    fn set_len(&self, len: u64) -> Result<(), io::Error> { unreachable!() 













}

    fn sync_data(&self) -> Result<(), io::Error> { unreachable!() 

}

    fn write(&self, offset: u64, data: &[u8]) -> Result<(), io::Error> { unreachable!() 








}
}
