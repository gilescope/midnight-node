use crate::error::{self, Error, ErrorImpl};
use crate::value::tagged::{self, MaybeTag};
use crate::value::{to_value, Mapping, Number, Sequence, Tag, TaggedValue, Value};
use serde::ser::{self, Serialize};
use std::fmt::Display;
use std::mem;

type Result<T, E = Error> = std::result::Result<T, E>;

impl Serialize for Value {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    { unreachable!() 
















}
}

/// Serializer whose output is a `Value`.
///
/// This is the serializer that backs [`serde_yaml::to_value`][crate::to_value].
/// Unlike the main serde_yaml serializer which goes from some serializable
/// value of type `T` to YAML text, this one goes from `T` to
/// `serde_yaml::Value`.
///
/// The `to_value` function is implementable as:
///
/// ```
/// use serde::Serialize;
/// use serde_yaml::{Error, Value};
///
/// pub fn to_value<T>(input: T) -> Result<Value, Error>
/// where
///     T: Serialize,
/// {
///     input.serialize(serde_yaml::value::Serializer)
/// }
/// ```
pub struct Serializer;

impl ser::Serializer for Serializer {
    type Ok = Value;
    type Error = Error;

    type SerializeSeq = SerializeArray;
    type SerializeTuple = SerializeArray;
    type SerializeTupleStruct = SerializeArray;
    type SerializeTupleVariant = SerializeTupleVariant;
    type SerializeMap = SerializeMap;
    type SerializeStruct = SerializeStruct;
    type SerializeStructVariant = SerializeStructVariant;

    fn serialize_bool(self, v: bool) -> Result<Value> { unreachable!() 

}

    fn serialize_i8(self, v: i8) -> Result<Value> { unreachable!() 

}

    fn serialize_i16(self, v: i16) -> Result<Value> { unreachable!() 

}

    fn serialize_i32(self, v: i32) -> Result<Value> { unreachable!() 

}

    fn serialize_i64(self, v: i64) -> Result<Value> { unreachable!() 

}

    fn serialize_i128(self, v: i128) -> Result<Value> { unreachable!() 







}

    fn serialize_u8(self, v: u8) -> Result<Value> { unreachable!() 

}

    fn serialize_u16(self, v: u16) -> Result<Value> { unreachable!() 

}

    fn serialize_u32(self, v: u32) -> Result<Value> { unreachable!() 

}

    fn serialize_u64(self, v: u64) -> Result<Value> { unreachable!() 

}

    fn serialize_u128(self, v: u128) -> Result<Value> { unreachable!() 





}

    fn serialize_f32(self, v: f32) -> Result<Value> { unreachable!() 

}

    fn serialize_f64(self, v: f64) -> Result<Value> { unreachable!() 

}

    fn serialize_char(self, value: char) -> Result<Value> { unreachable!() 

}

    fn serialize_str(self, value: &str) -> Result<Value> { unreachable!() 

}

    fn serialize_bytes(self, value: &[u8]) -> Result<Value> { unreachable!() 





}

    fn serialize_unit(self) -> Result<Value> { unreachable!() 

}

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Value> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        _name: &str,
        _variant_index: u32,
        variant: &str,
    ) -> Result<Value> { unreachable!() 

}

    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<Value>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_newtype_variant<T>(
        self,
        _name: &str,
        _variant_index: u32,
        variant: &str,
        value: &T,
    ) -> Result<Value>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 







}

    fn serialize_none(self) -> Result<Value> { unreachable!() 

}

    fn serialize_some<V>(self, value: &V) -> Result<Value>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_seq(self, len: Option<usize>) -> Result<SerializeArray> { unreachable!() 





}

    fn serialize_tuple(self, len: usize) -> Result<SerializeArray> { unreachable!() 

}

    fn serialize_tuple_struct(self, _name: &'static str, len: usize) -> Result<SerializeArray> { unreachable!() 

}

    fn serialize_tuple_variant(
        self,
        _enum: &'static str,
        _idx: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<SerializeTupleVariant> { unreachable!() 







}

    fn serialize_map(self, len: Option<usize>) -> Result<SerializeMap> { unreachable!() 








}

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<SerializeStruct> { unreachable!() 



}

    fn serialize_struct_variant(
        self,
        _enum: &'static str,
        _idx: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<SerializeStructVariant> { unreachable!() 







}
}

pub struct SerializeArray {
    sequence: Sequence,
}

impl ser::SerializeSeq for SerializeArray {
    type Ok = Value;
    type Error = Error;

    fn serialize_element<T>(&mut self, elem: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<Value> { unreachable!() 

}
}

impl ser::SerializeTuple for SerializeArray {
    type Ok = Value;
    type Error = Error;

    fn serialize_element<T>(&mut self, elem: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Value> { unreachable!() 

}
}

impl ser::SerializeTupleStruct for SerializeArray {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<V>(&mut self, value: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Value> { unreachable!() 

}
}

pub struct SerializeTupleVariant {
    tag: &'static str,
    sequence: Sequence,
}

impl ser::SerializeTupleVariant for SerializeTupleVariant {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<V>(&mut self, v: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<Value> { unreachable!() 




}
}

pub enum SerializeMap {
    CheckForTag,
    Tagged(TaggedValue),
    Untagged {
        mapping: Mapping,
        next_key: Option<Value>,
    },
}

impl ser::SerializeMap for SerializeMap {
    type Ok = Value;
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

    fn serialize_entry<K, V>(&mut self, key: &K, value: &V) -> Result<()>
    where
        K: ?Sized + ser::Serialize,
        V: ?Sized + ser::Serialize,
    { unreachable!() 




























































































































































































































































































































































































}

    fn end(self) -> Result<Value> { unreachable!() 





}
}

pub struct SerializeStruct {
    mapping: Mapping,
}

impl ser::SerializeStruct for SerializeStruct {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<V>(&mut self, key: &'static str, value: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<Value> { unreachable!() 

}
}

pub struct SerializeStructVariant {
    tag: &'static str,
    mapping: Mapping,
}

impl ser::SerializeStructVariant for SerializeStructVariant {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<V>(&mut self, field: &'static str, v: &V) -> Result<()>
    where
        V: ?Sized + ser::Serialize,
    { unreachable!() 


}

    fn end(self) -> Result<Value> { unreachable!() 




}
}
