use base16ct::HexDisplay;
use core::fmt;
use core::marker::PhantomData;
use serde::{
    Serializer,
    de::{Error, Unexpected, Visitor},
};

#[cfg(feature = "alloc")]
use alloc::vec::Vec;

pub(crate) fn serialize_hex<S, T, const UPPERCASE: bool>(
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: AsRef<[u8]>,
{ unreachable!() 







}

pub(crate) fn serialize_hex_lower_or_bin<S, T>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: AsRef<[u8]>,
{ unreachable!() 





}

/// Serialize the given type as upper case hex when using human-readable
/// formats or binary if the format is binary.
pub(crate) fn serialize_hex_upper_or_bin<S, T>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: AsRef<[u8]>,
{ unreachable!() 





}

pub(crate) trait LengthCheck {
    fn length_check(buffer_length: usize, data_length: usize) -> bool;
    fn expecting(
        formatter: &mut fmt::Formatter<'_>,
        data_type: &str,
        data_length: usize,
    ) -> fmt::Result;
}

pub(crate) struct StrIntoBufVisitor<'b, T: LengthCheck>(pub &'b mut [u8], pub PhantomData<T>);

impl<'b, T: LengthCheck> Visitor<'_> for StrIntoBufVisitor<'b, T> {
    type Value = &'b [u8];

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    { unreachable!() 









}
}

#[cfg(feature = "alloc")]
pub(crate) struct StrIntoVecVisitor;

#[cfg(feature = "alloc")]
impl Visitor<'_> for StrIntoVecVisitor {
    type Value = Vec<u8>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    { unreachable!() 

}
}

pub(crate) struct SliceVisitor<'b, T: LengthCheck>(pub &'b mut [u8], pub PhantomData<T>);

impl<'b, T: LengthCheck> Visitor<'_> for SliceVisitor<'b, T> {
    type Value = &'b [u8];

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: Error,
    { unreachable!() 









}

    #[cfg(feature = "alloc")]
    fn visit_byte_buf<E>(self, mut v: Vec<u8>) -> Result<Self::Value, E>
    where
        E: Error,
    { unreachable!() 









}
}

#[cfg(feature = "alloc")]
pub(crate) struct VecVisitor;

#[cfg(feature = "alloc")]
impl Visitor<'_> for VecVisitor {
    type Value = Vec<u8>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: Error,
    { unreachable!() 

}

    fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
    where
        E: Error,
    { unreachable!() 

}
}
