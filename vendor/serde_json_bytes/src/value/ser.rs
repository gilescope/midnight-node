use crate::map::Map;
use crate::value::{to_value, Value};
use crate::{lib::*, ByteString};
use serde::de::Unexpected;
use serde::ser::{Impossible, Serialize};
use serde_json::error::{Error, Result};
use serde_json::Number;

#[cfg(feature = "arbitrary_precision")]
use serde::serde_if_integer128;

impl Serialize for Value {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> result::Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    { unreachable!() 
















}
}

/// Serializer whose output is a `Value`.
///
/// This is the serializer that backs [`serde_json::to_value`][crate::to_value].
/// Unlike the main serde_json serializer which goes from some serializable
/// value of type `T` to JSON text, this one goes from `T` to
/// `serde_json::Value`.
///
/// The `to_value` function is implementable as:
///
/// ```
/// use serde::Serialize;
/// use serde_json::{Error, Value};
///
/// pub fn to_value<T>(input: T) -> Result<Value, Error>
/// where
///     T: Serialize,
/// {
///     input.serialize(serde_json::value::Serializer)
/// }
/// ```
pub struct Serializer;

impl serde::Serializer for Serializer {
    type Ok = Value;
    type Error = Error;

    type SerializeSeq = SerializeVec;
    type SerializeTuple = SerializeVec;
    type SerializeTupleStruct = SerializeVec;
    type SerializeTupleVariant = SerializeTupleVariant;
    type SerializeMap = SerializeMap;
    type SerializeStruct = SerializeMap;
    type SerializeStructVariant = SerializeStructVariant;

    #[inline]
    fn serialize_bool(self, value: bool) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_i8(self, value: i8) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_i16(self, value: i16) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_i32(self, value: i32) -> Result<Value> { unreachable!() 

}

    fn serialize_i64(self, value: i64) -> Result<Value> { unreachable!() 

}

    #[cfg(feature = "arbitrary_precision")]
    serde_if_integer128! {
        fn serialize_i128(self, value: i128) -> Result<Value> {
            Ok(Value::Number(value.into()))
        }
    }

    #[inline]
    fn serialize_u8(self, value: u8) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_u16(self, value: u16) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_u32(self, value: u32) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_u64(self, value: u64) -> Result<Value> { unreachable!() 

}

    #[cfg(feature = "arbitrary_precision")]
    serde_if_integer128! {
        fn serialize_u128(self, value: u128) -> Result<Value> {
            Ok(Value::Number(value.into()))
        }
    }

    #[inline]
    fn serialize_f32(self, value: f32) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_f64(self, value: f64) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_char(self, value: char) -> Result<Value> { unreachable!() 



}

    #[inline]
    fn serialize_str(self, value: &str) -> Result<Value> { unreachable!() 

}

    fn serialize_bytes(self, value: &[u8]) -> Result<Value> { unreachable!() 


}

    #[inline]
    fn serialize_unit(self) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_unit_struct(self, _name: &'static str) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<Value>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Value>
    where
        T: ?Sized + Serialize,
    { unreachable!() 



}

    #[inline]
    fn serialize_none(self) -> Result<Value> { unreachable!() 

}

    #[inline]
    fn serialize_some<T>(self, value: &T) -> Result<Value>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq> { unreachable!() 



}

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple> { unreachable!() 

}

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct> { unreachable!() 

}

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant> { unreachable!() 




}

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> { unreachable!() 




}

    fn serialize_struct(self, name: &'static str, len: usize) -> Result<Self::SerializeStruct> { unreachable!() 





}

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> { unreachable!() 




}

    fn collect_str<T>(self, value: &T) -> Result<Value>
    where
        T: ?Sized + Display,
    { unreachable!() 

}
}

pub struct SerializeVec {
    vec: Vec<Value>,
}

pub struct SerializeTupleVariant {
    name: String,
    vec: Vec<Value>,
}

pub enum SerializeMap {
    Map {
        map: Map<ByteString, Value>,
        next_key: Option<String>,
    },
    #[cfg(feature = "arbitrary_precision")]
    Number { out_value: Option<Value> },
}

pub struct SerializeStructVariant {
    name: String,
    map: Map<ByteString, Value>,
}

impl serde::ser::SerializeSeq for SerializeVec {
    type Ok = Value;
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<Value> { unreachable!() 

}
}

impl serde::ser::SerializeTuple for SerializeVec {
    type Ok = Value;
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Value> { unreachable!() 

}
}

impl serde::ser::SerializeTupleStruct for SerializeVec {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Value> { unreachable!() 

}
}

impl serde::ser::SerializeTupleVariant for SerializeTupleVariant {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<Value> { unreachable!() 





}
}

impl serde::ser::SerializeMap for SerializeMap {
    type Ok = Value;
    type Error = Error;

    fn serialize_key<T>(&mut self, key: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 










}

    fn serialize_value<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 















}

    fn end(self) -> Result<Value> { unreachable!() 





}
}

struct MapKeySerializer;

fn key_must_be_a_string() -> Error { unreachable!() 



}

impl serde::Serializer for MapKeySerializer {
    type Ok = String;
    type Error = Error;

    type SerializeSeq = Impossible<String, Error>;
    type SerializeTuple = Impossible<String, Error>;
    type SerializeTupleStruct = Impossible<String, Error>;
    type SerializeTupleVariant = Impossible<String, Error>;
    type SerializeMap = Impossible<String, Error>;
    type SerializeStruct = Impossible<String, Error>;
    type SerializeStructVariant = Impossible<String, Error>;

    #[inline]
    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<String> { unreachable!() 

}

    #[inline]
    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<String>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    fn serialize_bool(self, _value: bool) -> Result<String> { unreachable!() 

}

    fn serialize_i8(self, value: i8) -> Result<String> { unreachable!() 

}

    fn serialize_i16(self, value: i16) -> Result<String> { unreachable!() 

}

    fn serialize_i32(self, value: i32) -> Result<String> { unreachable!() 

}

    fn serialize_i64(self, value: i64) -> Result<String> { unreachable!() 

}

    fn serialize_u8(self, value: u8) -> Result<String> { unreachable!() 

}

    fn serialize_u16(self, value: u16) -> Result<String> { unreachable!() 

}

    fn serialize_u32(self, value: u32) -> Result<String> { unreachable!() 

}

    fn serialize_u64(self, value: u64) -> Result<String> { unreachable!() 

}

    fn serialize_f32(self, _value: f32) -> Result<String> { unreachable!() 

}

    fn serialize_f64(self, _value: f64) -> Result<String> { unreachable!() 

}

    #[inline]
    fn serialize_char(self, value: char) -> Result<String> { unreachable!() 





}

    #[inline]
    fn serialize_str(self, value: &str) -> Result<String> { unreachable!() 

}

    fn serialize_bytes(self, _value: &[u8]) -> Result<String> { unreachable!() 

}

    fn serialize_unit(self) -> Result<String> { unreachable!() 

}

    fn serialize_unit_struct(self, _name: &'static str) -> Result<String> { unreachable!() 

}

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<String>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    fn serialize_none(self) -> Result<String> { unreachable!() 

}

    fn serialize_some<T>(self, _value: &T) -> Result<String>
    where
        T: ?Sized + Serialize,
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
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> { unreachable!() 

}

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> { unreachable!() 

}

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> { unreachable!() 

}

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> { unreachable!() 

}

    fn collect_str<T>(self, value: &T) -> Result<String>
    where
        T: ?Sized + Display,
    { unreachable!() 

}
}

impl serde::ser::SerializeStruct for SerializeMap {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 












}

    fn end(self) -> Result<Value> { unreachable!() 







}
}

impl serde::ser::SerializeStructVariant for SerializeStructVariant {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<Value> { unreachable!() 





}
}

#[cfg(feature = "arbitrary_precision")]
struct NumberValueEmitter;

#[cfg(feature = "arbitrary_precision")]
fn invalid_number() -> Error { unreachable!() 



}

#[cfg(feature = "arbitrary_precision")]
impl serde::ser::Serializer for NumberValueEmitter {
    type Ok = Value;
    type Error = Error;

    type SerializeSeq = Impossible<Value, Error>;
    type SerializeTuple = Impossible<Value, Error>;
    type SerializeTupleStruct = Impossible<Value, Error>;
    type SerializeTupleVariant = Impossible<Value, Error>;
    type SerializeMap = Impossible<Value, Error>;
    type SerializeStruct = Impossible<Value, Error>;
    type SerializeStructVariant = Impossible<Value, Error>;

    fn serialize_bool(self, _v: bool) -> Result<Value> { unreachable!() 

}

    fn serialize_i8(self, _v: i8) -> Result<Value> { unreachable!() 

}

    fn serialize_i16(self, _v: i16) -> Result<Value> { unreachable!() 

}

    fn serialize_i32(self, _v: i32) -> Result<Value> { unreachable!() 

}

    fn serialize_i64(self, _v: i64) -> Result<Value> { unreachable!() 

}

    fn serialize_u8(self, _v: u8) -> Result<Value> { unreachable!() 

}

    fn serialize_u16(self, _v: u16) -> Result<Value> { unreachable!() 

}

    fn serialize_u32(self, _v: u32) -> Result<Value> { unreachable!() 

}

    fn serialize_u64(self, _v: u64) -> Result<Value> { unreachable!() 

}

    fn serialize_f32(self, _v: f32) -> Result<Value> { unreachable!() 

}

    fn serialize_f64(self, _v: f64) -> Result<Value> { unreachable!() 

}

    fn serialize_char(self, _v: char) -> Result<Value> { unreachable!() 

}

    fn serialize_str(self, value: &str) -> Result<Value> { unreachable!() 


}

    fn serialize_bytes(self, _value: &[u8]) -> Result<Value> { unreachable!() 

}

    fn serialize_none(self) -> Result<Value> { unreachable!() 

}

    fn serialize_some<T>(self, _value: &T) -> Result<Value>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    fn serialize_unit(self) -> Result<Value> { unreachable!() 

}

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Value> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<Value> { unreachable!() 

}

    fn serialize_newtype_struct<T>(self, _name: &'static str, _value: &T) -> Result<Value>
    where
        T: ?Sized + Serialize,
    { unreachable!() 

}

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Value>
    where
        T: ?Sized + Serialize,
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
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> { unreachable!() 

}

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> { unreachable!() 

}

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Self::SerializeStruct> { unreachable!() 

}

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> { unreachable!() 

}
}
