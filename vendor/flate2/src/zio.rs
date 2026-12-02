use std::io;
use std::io::prelude::*;
use std::mem;

use crate::{
    Compress, CompressError, Decompress, DecompressError, FlushCompress, FlushDecompress, Status,
};

#[derive(Debug)]
pub struct Writer<W: Write, D: Ops> {
    obj: Option<W>,
    pub data: D,
    buf: Vec<u8>,
}

pub trait Ops {
    type Error: Into<io::Error>;
    type Flush: Flush;
    fn total_in(&self) -> u64;
    fn total_out(&self) -> u64;
    fn run(
        &mut self,
        input: &[u8],
        output: &mut [u8],
        flush: Self::Flush,
    ) -> Result<Status, Self::Error>;
    fn run_vec(
        &mut self,
        input: &[u8],
        output: &mut Vec<u8>,
        flush: Self::Flush,
    ) -> Result<Status, Self::Error>;
}

impl Ops for Compress {
    type Error = CompressError;
    type Flush = FlushCompress;
    fn total_in(&self) -> u64 { unreachable!() 

}
    fn total_out(&self) -> u64 { unreachable!() 

}
    fn run(
        &mut self,
        input: &[u8],
        output: &mut [u8],
        flush: FlushCompress,
    ) -> Result<Status, CompressError> { unreachable!() 

}
    fn run_vec(
        &mut self,
        input: &[u8],
        output: &mut Vec<u8>,
        flush: FlushCompress,
    ) -> Result<Status, CompressError> { unreachable!() 

}
}

impl Ops for Decompress {
    type Error = DecompressError;
    type Flush = FlushDecompress;
    fn total_in(&self) -> u64 { unreachable!() 

}
    fn total_out(&self) -> u64 { unreachable!() 

}
    fn run(
        &mut self,
        input: &[u8],
        output: &mut [u8],
        flush: FlushDecompress,
    ) -> Result<Status, DecompressError> { unreachable!() 

}
    fn run_vec(
        &mut self,
        input: &[u8],
        output: &mut Vec<u8>,
        flush: FlushDecompress,
    ) -> Result<Status, DecompressError> { unreachable!() 

}
}

pub trait Flush {
    fn none() -> Self;
    fn sync() -> Self;
    fn finish() -> Self;
}

impl Flush for FlushCompress {
    fn none() -> Self { unreachable!() 

}

    fn sync() -> Self { unreachable!() 

}

    fn finish() -> Self { unreachable!() 

}
}

impl Flush for FlushDecompress {
    fn none() -> Self { unreachable!() 

}

    fn sync() -> Self { unreachable!() 

}

    fn finish() -> Self { unreachable!() 

}
}

pub fn read<R, D>(obj: &mut R, data: &mut D, dst: &mut [u8]) -> io::Result<usize>
where
    R: BufRead,
    D: Ops,
{ unreachable!() 


































}

impl<W: Write, D: Ops> Writer<W, D> {
    pub fn new(w: W, d: D) -> Writer<W, D> { unreachable!() 





}

    pub fn finish(&mut self) -> io::Result<()> { unreachable!() 











}

    pub fn replace(&mut self, w: W) -> W { unreachable!() 


}

    pub fn get_ref(&self) -> &W { unreachable!() 

}

    pub fn get_mut(&mut self) -> &mut W { unreachable!() 

}

    // Note that this should only be called if the outer object is just about
    // to be consumed!
    //
    // (e.g. an implementation of `into_inner`)
    pub fn take_inner(&mut self) -> W { unreachable!() 

}

    pub fn is_present(&self) -> bool { unreachable!() 

}

    // Returns total written bytes and status of underlying codec
    pub(crate) fn write_with_status(&mut self, buf: &[u8]) -> io::Result<(usize, Status)> { unreachable!() 



























}

    fn dump(&mut self) -> io::Result<()> { unreachable!() 










}
}

impl<W: Write, D: Ops> Write for Writer<W, D> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> { unreachable!() 

}

    fn flush(&mut self) -> io::Result<()> { unreachable!() 





















}
}

impl<W: Write, D: Ops> Drop for Writer<W, D> {
    fn drop(&mut self) { unreachable!() 



}
}
