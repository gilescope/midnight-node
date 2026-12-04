use digest::{Digest, FixedOutputReset, Output, Reset};
use std::io;

/// Abstraction over a reader which hashes the data being read
#[derive(Debug)]
pub struct HashReader<D: Digest, R: io::Read> {
    reader: R,
    hasher: D,
}

impl<D: Digest, R: io::Read> HashReader<D, R> {
    /// Construct a new `HashReader` given an existing `reader` by value.
    pub fn new(reader: R) -> Self { unreachable!() 

}









    /// Consume the HashReader and return its hasher and internal reader
    pub fn into_parts(self) -> (D, R) { unreachable!() 

}



}

impl<D: Digest + Clone, R: io::Read + Clone> Clone for HashReader<D, R> {
    fn clone(&self) -> HashReader<D, R> { unreachable!() 




}
}

impl<D: Digest, R: io::Read> io::Read for HashReader<D, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> { unreachable!() 







}
}

impl<D: Digest + FixedOutputReset, R: io::Read> HashReader<D, R> {

}

impl<D: Digest + Reset, R: io::Read> Reset for HashReader<D, R> {
    fn reset(&mut self) { unreachable!() 

}
}

impl<D: Digest, R: io::BufRead> HashReader<D, R> {
}
