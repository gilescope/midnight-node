use serde::{ser, Serialize};

use crate::error::{Error, Result};
use crate::ser::flavors::Flavor;
use crate::varint::*;

/// A `serde` compatible serializer, generic over "Flavors" of serializing plugins.
///
/// It should rarely be necessary to directly use this type unless you are implementing your
/// own [`SerFlavor`].
///
/// See the docs for [`SerFlavor`] for more information about "flavors" of serialization
///
/// [`SerFlavor`]: crate::ser_flavors::Flavor
pub struct Serializer<F>
where
    F: Flavor,
{
    /// This is the Flavor(s) that will be used to modify or store any bytes generated
    /// by serialization
    pub output: F,
}

impl<F: Flavor> Serializer<F> {
    /// Attempt to push a variably encoded [usize] into the output data stream
    #[inline]
    pub(crate) fn try_push_varint_usize(&mut self, data: usize) -> Result<()> { unreachable!() 



}

    /// Attempt to push a variably encoded [u128] into the output data stream
    #[inline]
    pub(crate) fn try_push_varint_u128(&mut self, data: u128) -> Result<()> { unreachable!() 



}

    /// Attempt to push a variably encoded [u64] into the output data stream
    #[inline]
    pub(crate) fn try_push_varint_u64(&mut self, data: u64) -> Result<()> { unreachable!() 



}

    /// Attempt to push a variably encoded [u32] into the output data stream
    #[inline]
    pub(crate) fn try_push_varint_u32(&mut self, data: u32) -> Result<()> { unreachable!() 



}

    /// Attempt to push a variably encoded [u16] into the output data stream
    #[inline]
    pub(crate) fn try_push_varint_u16(&mut self, data: u16) -> Result<()> { unreachable!() 



}
}

impl<F> ser::Serializer for &mut Serializer<F>
where
    F: Flavor,
{
    type Ok = ();

    type Error = Error;

    // Associated types for keeping track of additional state while serializing
    // compound data structures like sequences and maps. In this case no
    // additional state is required beyond what is already stored in the
    // Serializer struct.
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    #[inline]
    fn is_human_readable(&self) -> bool { unreachable!() 

}

    #[inline]
    fn serialize_bool(self, v: bool) -> Result<()> { unreachable!() 

}

    #[inline]
    fn serialize_i8(self, v: i8) -> Result<()> { unreachable!() 

}

    #[inline]
    fn serialize_i16(self, v: i16) -> Result<()> { unreachable!() 



}

    #[inline]
    fn serialize_i32(self, v: i32) -> Result<()> { unreachable!() 



}

    #[inline]
    fn serialize_i64(self, v: i64) -> Result<()> { unreachable!() 



}

    #[inline]
    fn serialize_i128(self, v: i128) -> Result<()> { unreachable!() 



}

    #[inline]
    fn serialize_u8(self, v: u8) -> Result<()> { unreachable!() 



}

    #[inline]
    fn serialize_u16(self, v: u16) -> Result<()> { unreachable!() 


}

    #[inline]
    fn serialize_u32(self, v: u32) -> Result<()> { unreachable!() 


}

    #[inline]
    fn serialize_u64(self, v: u64) -> Result<()> { unreachable!() 


}

    #[inline]
    fn serialize_u128(self, v: u128) -> Result<()> { unreachable!() 


}

    #[inline]
    fn serialize_f32(self, v: f32) -> Result<()> { unreachable!() 




}

    #[inline]
    fn serialize_f64(self, v: f64) -> Result<()> { unreachable!() 




}

    #[inline]
    fn serialize_char(self, v: char) -> Result<()> { unreachable!() 



}

    #[inline]
    fn serialize_str(self, v: &str) -> Result<()> { unreachable!() 






}

    #[inline]
    fn serialize_bytes(self, v: &[u8]) -> Result<()> { unreachable!() 





}

    #[inline]
    fn serialize_none(self) -> Result<()> { unreachable!() 

}

    #[inline]
    fn serialize_some<T>(self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 


}

    #[inline]
    fn serialize_unit(self) -> Result<()> { unreachable!() 

}

    #[inline]
    fn serialize_unit_struct(self, _name: &'static str) -> Result<()> { unreachable!() 

}

    #[inline]
    fn serialize_unit_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
    ) -> Result<()> { unreachable!() 


}

    #[inline]
    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    #[inline]
    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        value: &T,
    ) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 



}

    #[inline]
    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq> { unreachable!() 



}

    #[inline]
    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> { unreachable!() 

}

    #[inline]
    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct> { unreachable!() 

}

    #[inline]
    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> { unreachable!() 



}

    #[inline]
    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap> { unreachable!() 



}

    #[inline]
    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> { unreachable!() 

}

    #[inline]
    fn serialize_struct_variant(
        self,
        _name: &'static str,
        variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> { unreachable!() 



}

    #[inline]
    fn collect_str<T>(self, value: &T) -> Result<Self::Ok>
    where
        T: core::fmt::Display + ?Sized,
    { unreachable!() 































































}
}

impl<F> ser::SerializeSeq for &mut Serializer<F>
where
    F: Flavor,
{
    // Must match the `Ok` type of the serializer.
    type Ok = ();
    // Must match the `Error` type of the serializer.
    type Error = Error;

    // Serialize a single element of the sequence.
    #[inline]
    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    // Close the sequence.
    #[inline]
    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<F> ser::SerializeTuple for &mut Serializer<F>
where
    F: Flavor,
{
    type Ok = ();
    type Error = Error;

    #[inline]
    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    #[inline]
    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<F> ser::SerializeTupleStruct for &mut Serializer<F>
where
    F: Flavor,
{
    type Ok = ();
    type Error = Error;

    #[inline]
    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    #[inline]
    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<F> ser::SerializeTupleVariant for &mut Serializer<F>
where
    F: Flavor,
{
    type Ok = ();
    type Error = Error;

    #[inline]
    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    #[inline]
    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<F> ser::SerializeMap for &mut Serializer<F>
where
    F: Flavor,
{
    type Ok = ();
    type Error = Error;

    #[inline]
    fn serialize_key<T>(&mut self, key: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    #[inline]
    fn serialize_value<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    #[inline]
    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<F> ser::SerializeStruct for &mut Serializer<F>
where
    F: Flavor,
{
    type Ok = ();
    type Error = Error;

    #[inline]
    fn serialize_field<T>(&mut self, _key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    #[inline]
    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<F> ser::SerializeStructVariant for &mut Serializer<F>
where
    F: Flavor,
{
    type Ok = ();
    type Error = Error;

    #[inline]
    fn serialize_field<T>(&mut self, _key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    #[inline]
    fn end(self) -> Result<()> { unreachable!() 

}
}

fn zig_zag_i16(n: i16) -> u16 { unreachable!() 

}

fn zig_zag_i32(n: i32) -> u32 { unreachable!() 

}

fn zig_zag_i64(n: i64) -> u64 { unreachable!() 

}

fn zig_zag_i128(n: i128) -> u128 { unreachable!() 

}
