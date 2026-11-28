use core::fmt::Write as _;

use toml_writer::TomlWrite as _;

use super::array::SerializeTupleVariant;
use super::array::SerializeValueArray;
use super::key::KeySerializer;
use super::Error;
use super::Style;
use super::ValueSerializer;
use crate::alloc_prelude::*;

#[doc(hidden)]
#[allow(clippy::large_enum_variant)]
pub enum SerializeMap<'d> {
    Datetime(SerializeDatetime<'d>),
    Table(SerializeTable<'d>),
}

impl<'d> SerializeMap<'d> {
    pub(crate) fn map(dst: &'d mut String, style: Style) -> Result<Self, Error> { unreachable!() 

}

    pub(crate) fn struct_(
        name: &'static str,
        dst: &'d mut String,
        style: Style,
    ) -> Result<Self, Error> { unreachable!() 





}
}

impl<'d> serde_core::ser::SerializeMap for SerializeMap<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_key<T>(&mut self, input: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 




}

    fn serialize_value<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 




}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 




}
}

impl<'d> serde_core::ser::SerializeStruct for SerializeMap<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 




}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 




}
}

#[doc(hidden)]
pub struct SerializeDatetime<'d> {
    dst: &'d mut String,
    inner: toml_datetime::ser::DatetimeSerializer,
}

impl<'d> SerializeDatetime<'d> {
    pub(crate) fn new(dst: &'d mut String) -> Self { unreachable!() 




}
}

impl<'d> serde_core::ser::SerializeMap for SerializeDatetime<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_key<T>(&mut self, _input: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 

}

    fn serialize_value<T>(&mut self, _value: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl<'d> serde_core::ser::SerializeStruct for SerializeDatetime<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 



}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 



}
}

fn dt_err(err: toml_datetime::ser::SerializerError) -> Error { unreachable!() 




}

#[doc(hidden)]
pub struct SerializeTable<'d> {
    dst: &'d mut String,
    seen_value: bool,
    key: Option<String>,
    style: Style,
}

impl<'d> SerializeTable<'d> {
    pub(crate) fn map(dst: &'d mut String, style: Style) -> Result<Self, Error> { unreachable!() 







}

    pub(crate) fn end(self) -> Result<&'d mut String, Error> { unreachable!() 





}
}

impl<'d> serde_core::ser::SerializeMap for SerializeTable<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_key<T>(&mut self, input: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 






}

    fn serialize_value<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 































}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl<'d> serde_core::ser::SerializeStruct for SerializeTable<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 




























}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

pub(crate) struct MapValueSerializer<'d> {
    dst: &'d mut String,
    is_none: &'d mut bool,
    style: Style,
}

impl<'d> MapValueSerializer<'d> {
    pub(crate) fn new(dst: &'d mut String, is_none: &'d mut bool, style: Style) -> Self { unreachable!() 





}
}

impl<'d> serde_core::ser::Serializer for MapValueSerializer<'d> {
    type Ok = &'d mut String;
    type Error = Error;
    type SerializeSeq = SerializeValueArray<'d>;
    type SerializeTuple = SerializeValueArray<'d>;
    type SerializeTupleStruct = SerializeValueArray<'d>;
    type SerializeTupleVariant = SerializeTupleVariant<'d>;
    type SerializeMap = SerializeMap<'d>;
    type SerializeStruct = SerializeMap<'d>;
    type SerializeStructVariant = SerializeStructVariant<'d>;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_bytes(self, value: &[u8]) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> { unreachable!() 


}

    fn serialize_some<T>(self, value: &T) -> Result<Self::Ok, Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 

}

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_unit_struct(self, name: &'static str) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> { unreachable!() 





}

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 

}

    fn serialize_newtype_variant<T>(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 






}

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> { unreachable!() 

}

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Self::Error> { unreachable!() 

}

    fn serialize_tuple_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> { unreachable!() 

}

    fn serialize_tuple_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> { unreachable!() 






}

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> { unreachable!() 

}

    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> { unreachable!() 

}

    fn serialize_struct_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> { unreachable!() 






}
}

pub struct SerializeStructVariant<'d> {
    inner: SerializeTable<'d>,
}

impl<'d> SerializeStructVariant<'d> {
    pub(crate) fn struct_(
        dst: &'d mut String,
        variant: &'static str,
        _len: usize,
        style: Style,
    ) -> Result<Self, Error> { unreachable!() 









}
}

impl<'d> serde_core::ser::SerializeStructVariant for SerializeStructVariant<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    #[inline]
    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 

}

    #[inline]
    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 




}
}
