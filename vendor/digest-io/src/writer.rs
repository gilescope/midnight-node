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









    /// Consume the HashWriter and return its hasher and internal writer
    pub fn into_parts(self) -> (D, W) { unreachable!() 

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

}

impl<D: Digest + Reset, W: io::Write> Reset for HashWriter<D, W> {
    fn reset(&mut self) { unreachable!() 

}
}
