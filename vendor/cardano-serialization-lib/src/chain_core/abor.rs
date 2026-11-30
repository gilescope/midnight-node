/// ABOR Encoder
pub struct Encoder {
    data: Vec<u8>,
    hole: Vec<(usize, usize)>,
    current_element: usize,
}

/// ABOR Types
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    U8 = 1,
    U16 = 2,
    U32 = 3,
    U64 = 4,
    U128 = 5,
    Bytes = 6,
    Array = 7,
}

impl Tag {
    pub fn from_u8(v: u8) -> Option<Tag> { unreachable!() 










}
}

impl Encoder {
    pub fn new() -> Self { unreachable!() 





}

    fn push_byte(self, u: u8) -> Self { unreachable!() 







}

    fn push_tag(self, tag: Tag) -> Self { unreachable!() 

}

    fn push_slice(self, s: &[u8]) -> Self { unreachable!() 







}

    fn incr(self) -> Self { unreachable!() 





}

    /// Add an unsigned byte
    pub fn u8(self, u: u8) -> Self { unreachable!() 

}

    /// Add a 16-bit unsigned value in little endian format
    pub fn u16(self, u: u16) -> Self { unreachable!() 

}

    /// Add a 32-bit unsigned value in little endian format
    pub fn u32(self, u: u32) -> Self { unreachable!() 

}

    /// Add a 64-bit unsigned value in little endian format
    pub fn u64(self, u: u64) -> Self { unreachable!() 

}

    /// Add a 128-bit unsigned value in little endian format
    pub fn u128(self, u: u128) -> Self { unreachable!() 

}

    /// cannot serialize more than 256 bytes of contiguous data
    pub fn bytes(self, bs: &[u8]) -> Self { unreachable!() 





}

    /// Array cannot contain more than 256 elements
    pub fn struct_start(self) -> Self { unreachable!() 










}

    /// Terminate an array
    pub fn struct_end(self) -> Self { unreachable!() 















}

    /// Finalize the encoder into an immutable array of data
    pub fn finalize(self) -> Box<[u8]> { unreachable!() 


}
}

/// Create a decoder on some data
pub struct Decoder<'a> {
    slice: &'a [u8],
    //ctx: Vec<usize>,
    //element: usize,
}

#[derive(Debug, Clone)]
pub enum DecodeError {
    EndOfStream,
    StreamTooSmall { want: usize, has: usize },
    StreamPending { left: usize },
    TypeUnknown(u8),
    TypeMismatch { got: Tag, expected: Tag },
}

impl<'a> Decoder<'a> {
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self { unreachable!() 

}

    #[must_use]
    fn pop(&mut self) -> Result<u8, DecodeError> { unreachable!() 







}

    #[must_use]
    fn expect_tag(&mut self, tag: Tag) -> Result<(), DecodeError> { unreachable!() 






}

    #[must_use]
    fn expect_size(&self, nb_bytes: usize) -> Result<(), DecodeError> { unreachable!() 








}

    #[must_use]
    fn expect_tag_size(&mut self, tag: Tag, nb_bytes: usize) -> Result<(), DecodeError> { unreachable!() 


}

    #[must_use]
    pub fn array(&mut self) -> Result<usize, DecodeError> { unreachable!() 



}

    #[must_use]
    pub fn u8(&mut self) -> Result<u8, DecodeError> { unreachable!() 



}

    #[must_use]
    pub fn u16(&mut self) -> Result<u16, DecodeError> { unreachable!() 








}

    #[must_use]
    pub fn u32(&mut self) -> Result<u32, DecodeError> { unreachable!() 








}

    #[must_use]
    pub fn u64(&mut self) -> Result<u64, DecodeError> { unreachable!() 








}

    #[must_use]
    pub fn u128(&mut self) -> Result<u128, DecodeError> { unreachable!() 








}

    #[must_use]
    pub fn bytes(&mut self) -> Result<Box<[u8]>, DecodeError> { unreachable!() 







}

    #[must_use]
    pub fn end(self) -> Result<(), DecodeError> { unreachable!() 







}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn serialize_unit1() {
        let v = 0xf1235_fc;
        let e = Encoder::new().u32(v).finalize();
        let mut d = Decoder::new(&e);
        let ev = d.u32().unwrap();
        assert_eq!(d.end().is_ok(), true);
        assert_eq!(v, ev)
    }

    #[test]
    pub fn serialize_unit2() {
        let v1 = 10;
        let v2 = 0x12345;
        let v3 = 0xffeeddcc00112233;
        let v4 = 0xffeeddcc0011223321490219480912;
        let bs1 = vec![1, 2, 3, 4, 5, 6, 7, 8, 9];
        let e = Encoder::new()
            .u16(v1)
            .u32(v2)
            .u64(v3)
            .u128(v4)
            .bytes(&bs1[..])
            .finalize();
        let mut d = Decoder::new(&e);
        let ev1 = d.u16().unwrap();
        let ev2 = d.u32().unwrap();
        let ev3 = d.u64().unwrap();
        let ev4 = d.u128().unwrap();
        let ebs1 = d.bytes().unwrap();
        let is_end = d.end();
        assert_eq!(v1, ev1);
        assert_eq!(v2, ev2);
        assert_eq!(v3, ev3);
        assert_eq!(v4, ev4);
        assert_eq!(&bs1[..], &ebs1[..]);
        assert_eq!(
            is_end.is_ok(),
            true,
            "not reached end {:?}",
            is_end.unwrap_err()
        );
    }
}
