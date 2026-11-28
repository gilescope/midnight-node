//! YAML Serialization
//!
//! This module provides YAML serialization with the type `Serializer`.

use crate::error::{self, Error, ErrorImpl};
use crate::libyaml;
use crate::libyaml::emitter::{Emitter, Event, Mapping, Scalar, ScalarStyle, Sequence};
use crate::value::tagged::{self, MaybeTag};
use serde::de::Visitor;
use serde::ser::{self, Serializer as _};
use std::fmt::{self, Display};
use std::io;
use std::marker::PhantomData;
use std::mem;
use std::num;
use std::str;

type Result<T, E = Error> = std::result::Result<T, E>;

/// A structure for serializing Rust values into YAML.
///
/// # Example
///
/// ```
/// use anyhow::Result;
/// use serde::Serialize;
/// use std::collections::BTreeMap;
///
/// fn main() -> Result<()> {
///     let mut buffer = Vec::new();
///     let mut ser = serde_yaml::Serializer::new(&mut buffer);
///
///     let mut object = BTreeMap::new();
///     object.insert("k", 107);
///     object.serialize(&mut ser)?;
///
///     object.insert("J", 74);
///     object.serialize(&mut ser)?;
///
///     assert_eq!(buffer, b"k: 107\n---\nJ: 74\nk: 107\n");
///     Ok(())
/// }
/// ```
pub struct Serializer<W> {
    depth: usize,
    state: State,
    emitter: Emitter<'static>,
    writer: PhantomData<W>,
}

enum State {
    NothingInParticular,
    CheckForTag,
    CheckForDuplicateTag,
    FoundTag(String),
    AlreadyTagged,
}

impl<W> Serializer<W>
where
    W: io::Write,
{
    /// Creates a new YAML serializer.
    pub fn new(writer: W) -> Self { unreachable!() 











}

    /// Calls [`.flush()`](io::Write::flush) on the underlying `io::Write`
    /// object.
    pub fn flush(&mut self) -> Result<()> { unreachable!() 


}

    /// Unwrap the underlying `io::Write` object from the `Serializer`.
    pub fn into_inner(mut self) -> Result<W> { unreachable!() 




}

    fn emit_scalar(&mut self, mut scalar: Scalar) -> Result<()> { unreachable!() 







}

    fn emit_sequence_start(&mut self) -> Result<()> { unreachable!() 





}

    fn emit_sequence_end(&mut self) -> Result<()> { unreachable!() 


}

    fn emit_mapping_start(&mut self) -> Result<()> { unreachable!() 





}

    fn emit_mapping_end(&mut self) -> Result<()> { unreachable!() 


}

    fn value_start(&mut self) -> Result<()> { unreachable!() 





}

    fn value_end(&mut self) -> Result<()> { unreachable!() 





}

    fn take_tag(&mut self) -> Option<String> { unreachable!() 










}

    fn flush_mapping_start(&mut self) -> Result<()> { unreachable!() 







}
}

impl<'a, W> ser::Serializer for &'a mut Serializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = Error;

    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> Result<()> { unreachable!() 





}

    fn serialize_i8(self, v: i8) -> Result<()> { unreachable!() 





}

    fn serialize_i16(self, v: i16) -> Result<()> { unreachable!() 





}

    fn serialize_i32(self, v: i32) -> Result<()> { unreachable!() 





}

    fn serialize_i64(self, v: i64) -> Result<()> { unreachable!() 





}

    fn serialize_i128(self, v: i128) -> Result<()> { unreachable!() 





}

    fn serialize_u8(self, v: u8) -> Result<()> { unreachable!() 





}

    fn serialize_u16(self, v: u16) -> Result<()> { unreachable!() 





}

    fn serialize_u32(self, v: u32) -> Result<()> { unreachable!() 





}

    fn serialize_u64(self, v: u64) -> Result<()> { unreachable!() 





}

    fn serialize_u128(self, v: u128) -> Result<()> { unreachable!() 





}

    fn serialize_f32(self, v: f32) -> Result<()> { unreachable!() 











}

    fn serialize_f64(self, v: f64) -> Result<()> { unreachable!() 











}

    fn serialize_char(self, value: char) -> Result<()> { unreachable!() 





}

    fn serialize_str(self, value: &str) -> Result<()> { unreachable!() 































































}

    fn serialize_bytes(self, _value: &[u8]) -> Result<()> { unreachable!() 

}

    fn serialize_unit(self) -> Result<()> { unreachable!() 





}

    fn serialize_unit_struct(self, _name: &'static str) -> Result<()> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<()> { unreachable!() 

}

    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 





}

    fn serialize_none(self) -> Result<()> { unreachable!() 

}

    fn serialize_some<V>(self, value: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> { unreachable!() 


}

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> { unreachable!() 


}

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct> { unreachable!() 


}

    fn serialize_tuple_variant(
        self,
        _enm: &'static str,
        _idx: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> { unreachable!() 






}

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap> { unreachable!() 











}

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> { unreachable!() 


}

    fn serialize_struct_variant(
        self,
        _enm: &'static str,
        _idx: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> { unreachable!() 






}

    fn collect_str<T>(self, value: &T) -> Result<Self::Ok>
    where
        T: ?Sized + Display,
    { unreachable!() 

















}
}

impl<'a, W> ser::SerializeSeq for &'a mut Serializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = Error;

    fn serialize_element<T>(&mut self, elem: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<'a, W> ser::SerializeTuple for &'a mut Serializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = Error;

    fn serialize_element<T>(&mut self, elem: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<'a, W> ser::SerializeTupleStruct for &'a mut Serializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = Error;

    fn serialize_field<V>(&mut self, value: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<'a, W> ser::SerializeTupleVariant for &'a mut Serializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = Error;

    fn serialize_field<V>(&mut self, v: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<'a, W> ser::SerializeMap for &'a mut Serializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = Error;

    fn serialize_key<T>(&mut self, key: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 


}

    fn serialize_value<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_entry<K, V>(&mut self, key: &K, value: &V) -> Result<(), Self::Error>
    where
        K: ?Sized + ser::Serialize,
        V: ?Sized + ser::Serialize,
    { unreachable!() 







}

    fn end(self) -> Result<()> { unreachable!() 








}
}

impl<'a, W> ser::SerializeStruct for &'a mut Serializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = Error;

    fn serialize_field<V>(&mut self, key: &'static str, value: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<()> { unreachable!() 

}
}

impl<'a, W> ser::SerializeStructVariant for &'a mut Serializer<W>
where
    W: io::Write,
{
    type Ok = ();
    type Error = Error;

    fn serialize_field<V>(&mut self, field: &'static str, v: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<()> { unreachable!() 

}
}

/// Serialize the given data structure as YAML into the IO stream.
///
/// Serialization can fail if `T`'s implementation of `Serialize` decides to
/// return an error.
pub fn to_writer<W, T>(writer: W, value: &T) -> Result<()>
where
    W: io::Write,
    T: ?Sized + ser::Serialize,
{ unreachable!() 


}

/// Serialize the given data structure as a String of YAML.
///
/// Serialization can fail if `T`'s implementation of `Serialize` decides to
/// return an error.
pub fn to_string<T>(value: &T) -> Result<String>
where
    T: ?Sized + ser::Serialize,
{ unreachable!() 



}
