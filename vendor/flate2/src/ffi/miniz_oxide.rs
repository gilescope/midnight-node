//! Implementation for `miniz_oxide` rust backend.

use std::convert::TryInto;
use std::fmt;

use ::miniz_oxide::deflate::core::CompressorOxide;
use ::miniz_oxide::inflate::stream::InflateState;
pub use ::miniz_oxide::*;

pub const MZ_NO_FLUSH: isize = MZFlush::None as isize;
pub const MZ_PARTIAL_FLUSH: isize = MZFlush::Partial as isize;
pub const MZ_SYNC_FLUSH: isize = MZFlush::Sync as isize;
pub const MZ_FULL_FLUSH: isize = MZFlush::Full as isize;
pub const MZ_FINISH: isize = MZFlush::Finish as isize;

use super::*;
use crate::mem;

// miniz_oxide doesn't provide any error messages (yet?)
#[derive(Clone, Default)]
pub struct ErrorMessage;

impl ErrorMessage {
    pub fn get(&self) -> Option<&str> { unreachable!() 

}
}

fn format_from_bool(zlib_header: bool) -> DataFormat { unreachable!() 





}

pub struct Inflate {
    inner: Box<InflateState>,
    total_in: u64,
    total_out: u64,
}

impl fmt::Debug for Inflate {
    fn fmt(&self, f: &mut fmt::Formatter) -> Result<(), fmt::Error> { unreachable!() 





}
}

impl From<FlushDecompress> for MZFlush {
    fn from(value: FlushDecompress) -> Self { unreachable!() 





}
}

impl InflateBackend for Inflate {
    fn make(zlib_header: bool, _window_bits: u8) -> Self { unreachable!() 







}

    fn decompress(
        &mut self,
        input: &[u8],
        output: &mut [u8],
        flush: FlushDecompress,
    ) -> Result<Status, DecompressError> { unreachable!() 


















}

    fn reset(&mut self, zlib_header: bool) { unreachable!() 



}
}

impl Backend for Inflate {
    #[inline]
    fn total_in(&self) -> u64 { unreachable!() 

}

    #[inline]
    fn total_out(&self) -> u64 { unreachable!() 

}
}

pub struct Deflate {
    inner: Box<CompressorOxide>,
    total_in: u64,
    total_out: u64,
}

impl fmt::Debug for Deflate {
    fn fmt(&self, f: &mut fmt::Formatter) -> Result<(), fmt::Error> { unreachable!() 





}
}

impl From<FlushCompress> for MZFlush {
    fn from(value: FlushCompress) -> Self { unreachable!() 






}
}

impl DeflateBackend for Deflate {
    fn make(level: Compression, zlib_header: bool, _window_bits: u8) -> Self { unreachable!() 













}

    fn compress(
        &mut self,
        input: &[u8],
        output: &mut [u8],
        flush: FlushCompress,
    ) -> Result<Status, CompressError> { unreachable!() 
















}

    fn reset(&mut self) { unreachable!() 



}
}

impl Backend for Deflate {
    #[inline]
    fn total_in(&self) -> u64 { unreachable!() 

}

    #[inline]
    fn total_out(&self) -> u64 { unreachable!() 

}
}
