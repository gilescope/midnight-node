use crate::types::{TypeName, Value};

// Encode len as a varint and store it at the end of output
pub(super) fn encode_varint_len(len: usize, output: &mut Vec<u8>) { unreachable!() 











}

// Decode a variable length int starting at the beginning of data
// Returns (decoded length, length consumed of `data`)
pub(super) fn decode_varint_len(data: &[u8]) -> (usize, usize) { unreachable!() 











}

impl<T: Value> Value for Vec<T> {
    type SelfType<'a>
        = Vec<T::SelfType<'a>>
    where
        Self: 'a;
    type AsBytes<'a>
        = Vec<u8>
    where
        Self: 'a;

    fn fixed_width() -> Option<usize> { unreachable!() 

}

    fn from_bytes<'a>(data: &'a [u8]) -> Vec<T::SelfType<'a>>
    where
        Self: 'a,
    { unreachable!() 















}

    fn as_bytes<'a, 'b: 'a>(value: &'a Vec<T::SelfType<'b>>) -> Vec<u8>
    where
        Self: 'b,
    { unreachable!() 















}

    fn type_name() -> TypeName { unreachable!() 

}
}
