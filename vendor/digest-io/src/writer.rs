use digest::{Digest, FixedOutputReset, Output, Reset};
use std::io;

/// Abstraction over a writer which hashes the data being written.
#[derive(Debug)]
pub struct HashWriter<D: Digest, W: io::Write> {
    writer: W,
    hasher: D,
}

impl<D: Digest, W: io::Write> HashWriter<D, W> {
    /// Construct a new `HashWriter` given an existing `writer` by value.
    pub fn new(writer: W) -> Self { unreachable!() 

}

    /// Construct a new `HashWriter` given an existing `hasher` and `writer` by value.
    pub fn new_from_parts(hasher: D, writer: W) -> Self { unreachable!() 

}

    /// Replace the writer with another writer
    pub fn replace_writer(&mut self, writer: W) { unreachable!() 

}

    /// Gets a reference to the underlying hasher
    pub fn get_hasher(&self) -> &D { unreachable!() 

}

    /// Gets a reference to the underlying writer
    pub fn get_writer(&self) -> &W { unreachable!() 

}

    /// Gets a mutable reference to the underlying hasher
    /// Updates to the digest are not written to the underlying writer
    pub fn get_hasher_mut(&mut self) -> &mut D { unreachable!() 

}

    /// Gets a mutable reference to the underlying writer
    /// Direct writes to the underlying writer are not hashed
    pub fn get_writer_mut(&mut self) -> &mut W { unreachable!() 

}

    /// Consume the HashWriter and return its hasher
    pub fn into_hasher(self) -> D { unreachable!() 

}

    /// Consume the HashWriter and return its internal writer
    pub fn into_inner_writer(self) -> W { unreachable!() 

}

    /// Consume the HashWriter and return its hasher and internal writer
    pub fn into_parts(self) -> (D, W) { unreachable!() 

}

    /// Retrieve result and consume HashWriter instance.
    pub fn finalize(self) -> Output<D> { unreachable!() 

}

    /// Write result into provided array and consume the HashWriter instance.
    pub fn finalize_into(self, out: &mut Output<D>) { unreachable!() 

}

    /// Get output size of the hasher
    pub fn output_size() -> usize { unreachable!() 

}
}

impl<D: Digest + Clone, W: io::Write + Clone> Clone for HashWriter<D, W> {
    fn clone(&self) -> HashWriter<D, W> { unreachable!() 




}
}

impl<D: Digest, W: io::Write> io::Write for HashWriter<D, W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> { unreachable!() 







}

    fn flush(&mut self) -> io::Result<()> { unreachable!() 

}
}

impl<D: Digest + FixedOutputReset, W: io::Write> HashWriter<D, W> {
    /// Retrieve result and reset hasher instance.
    pub fn finalize_reset(&mut self) -> Output<D> { unreachable!() 

}

    /// Write result into provided array and reset the hasher instance.
    pub fn finalize_into_reset(&mut self, out: &mut Output<D>) { unreachable!() 

}
}

impl<D: Digest + Reset, W: io::Write> Reset for HashWriter<D, W> {
    fn reset(&mut self) { unreachable!() 

}
}
