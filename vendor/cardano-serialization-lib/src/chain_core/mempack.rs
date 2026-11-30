use std::error::Error;
use std::fmt;
use std::num::{NonZeroU32, NonZeroU64};

/// A local memory buffer to serialize data to
pub struct WriteBuf(Vec<u8>);

impl WriteBuf {
    pub fn new() -> Self { unreachable!() 

}

    pub fn put_u8(&mut self, v: u8) { unreachable!() 

}
    pub fn put_u16(&mut self, v: u16) { unreachable!() 

}
    pub fn put_u32(&mut self, v: u32) { unreachable!() 

}
    pub fn put_u64(&mut self, v: u64) { unreachable!() 

}
    pub fn put_u128(&mut self, v: u128) { unreachable!() 

}
    pub fn put_bytes(&mut self, v: &[u8]) { unreachable!() 

}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// Return the number of bytes left and the number of bytes demanded
    NotEnoughBytes(usize, usize),
    /// Data is left in the buffer
    UnconsumedData(usize),
    /// Expecting a size that is above the limit
    SizeTooBig(usize, usize),
    /// Structure of data is not what it should be
    StructureInvalid(String),
    /// Unknown enumeration tag
    UnknownTag(u32),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 















}
}

impl Error for ReadError {}

/// A local memory slice to read from memory
pub struct ReadBuf<'a> {
    offset: usize,
    data: &'a [u8],
    //trace: Vec<(usize, String)>,
}

impl<'a> ReadBuf<'a> {
    /// Create a readbuf from a slice
    pub fn from(slice: &'a [u8]) -> Self { unreachable!() 





}

    pub fn position(&self) -> usize { unreachable!() 

}

    fn left(&self) -> usize { unreachable!() 

}

    fn assure_size(&self, expected: usize) -> Result<(), ReadError> { unreachable!() 







}

    /// Check if everything has been properly consumed
    pub fn expect_end(&mut self) -> Result<(), ReadError> { unreachable!() 






}

    /// Check if we reach the end of the buffer
    pub fn is_end(&self) -> bool { unreachable!() 

}

    /// Skip a number of bytes from the buffer.
    pub fn skip_bytes(&mut self, sz: usize) -> Result<(), ReadError> { unreachable!() 



}

    /// Return a slice of the next bytes from the buffer
    pub fn get_slice(&mut self, sz: usize) -> Result<&'a [u8], ReadError> { unreachable!() 




}

    pub fn get_slice_end(&mut self) -> &'a [u8] { unreachable!() 



}

    pub fn into_slice_mut(&mut self, slice: &mut [u8]) -> Result<(), ReadError> { unreachable!() 



}

    /// Return a sub-buffer ending at the given byte offset
    pub fn split_to(&mut self, sz: usize) -> Result<ReadBuf<'a>, ReadError> { unreachable!() 


}

    /// Peek at the next u8 from the buffer. the cursor is **not** advanced to the next byte.
    pub fn peek_u8(&mut self) -> Result<u8, ReadError> { unreachable!() 



}

    /// Return the next u8 from the buffer
    pub fn get_u8(&mut self) -> Result<u8, ReadError> { unreachable!() 




}

    /// Return the next u16 from the buffer
    pub fn get_u16(&mut self) -> Result<u16, ReadError> { unreachable!() 




}

    /// Return the next u32 from the buffer
    pub fn get_u32(&mut self) -> Result<u32, ReadError> { unreachable!() 




}

    pub fn get_nz_u32(&mut self) -> Result<NonZeroU32, ReadError> { unreachable!() 


}

    /// Return the next u64 from the buffer
    pub fn get_u64(&mut self) -> Result<u64, ReadError> { unreachable!() 




}

    pub fn get_nz_u64(&mut self) -> Result<NonZeroU64, ReadError> { unreachable!() 


}

    /// Return the next u128 from the buffer
    pub fn get_u128(&mut self) -> Result<u128, ReadError> { unreachable!() 




}

    /*
    pub fn trace(&mut self, s: &str) {
        self.trace.push((self.offset, s.to_string()))
    }
    */

    pub fn debug(&self) -> String { unreachable!() 










}
}

pub trait Readable: Sized {
    fn read<'a>(buf: &mut ReadBuf<'a>) -> Result<Self, ReadError>;

    fn read_validate<'a>(buf: &mut ReadBuf<'a>) -> Result<(), ReadError> { unreachable!() 

}
}

impl Readable for () {
    fn read<'a>(_: &mut ReadBuf<'a>) -> Result<(), ReadError> { unreachable!() 

}
    fn read_validate<'a>(buf: &mut ReadBuf<'a>) -> Result<(), ReadError> { unreachable!() 

}
}

macro_rules! read_prim_impl {
    ($Ty: ty, $meth: ident) => {
        impl Readable for $Ty {
            fn read<'a>(buf: &mut ReadBuf<'a>) -> Result<Self, ReadError> {
                buf.$meth()
            }
        }
    };
}

read_prim_impl! { u8, get_u8 }
read_prim_impl! { u16, get_u16 }
read_prim_impl! { u32, get_u32 }
read_prim_impl! { u64, get_u64 }
read_prim_impl! { u128, get_u128 }

macro_rules! read_array_impls {
    ($($N: expr)+) => {
        $(
        impl Readable for [u8; $N] {
            fn read<'a>(readbuf: &mut ReadBuf<'a>) -> Result<Self, ReadError> {
                let mut buf = [0u8; $N];
                buf.copy_from_slice(readbuf.get_slice($N)?);
                Ok(buf)
            }
        }
        )+
    };
}

read_array_impls! {
    4 8 12 16 20 24 28 32 64 96 128
}

/// read N times for a T elements in sequences
pub fn read_vec<'a, T: Readable>(readbuf: &mut ReadBuf<'a>, n: usize) -> Result<Vec<T>, ReadError> { unreachable!() 






}

/// Fill a mutable slice with as many T as filling requires
pub fn read_mut_slice<'a, T: Readable>(
    readbuf: &mut ReadBuf<'a>,
    v: &mut [T],
) -> Result<(), ReadError> { unreachable!() 





}

/// Transform a raw buffer into a Header
pub fn read_from_raw<T: Readable>(raw: &[u8]) -> Result<T, std::io::Error> { unreachable!() 


















}
