//! Buffer for serializing data.
//!
//! This is a copy and improvement of the `serde` private type:
//! <https://github.com/serde-rs/serde/blob/55a7cedd737278a9d75a2efd038c6f38b8c38bd6/serde/src/private/ser.rs#L338-L997>
//! The code is very stable in the `serde` crate, so no maintainability problem is expected.
//!
//! Since the type is private we copy the type here.
//! `serde` is licensed as MIT+Apache2, the same as this crate.
//!
//! This version carries improvements compared to `serde`'s version.
//! The types support 128-bit integers, which is supported for all targets in Rust 1.40+.
//! The [`ContentSerializer`] can also be configured to human readable or compact representation.

use crate::prelude::*;

pub(crate) enum Content {
    Bool(bool),

    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),

    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),

    F32(f32),
    F64(f64),

    Char(char),
    String(String),
    Bytes(Vec<u8>),

    None,
    Some(Box<Content>),

    Unit,
    UnitStruct(&'static str),
    UnitVariant(&'static str, u32, &'static str),
    NewtypeStruct(&'static str, Box<Content>),
    NewtypeVariant(&'static str, u32, &'static str, Box<Content>),

    Seq(Vec<Content>),
    Tuple(Vec<Content>),
    TupleStruct(&'static str, Vec<Content>),
    TupleVariant(&'static str, u32, &'static str, Vec<Content>),
    Map(Vec<(Content, Content)>),
    Struct(&'static str, Vec<(&'static str, Content)>),
    StructVariant(
        &'static str,
        u32,
        &'static str,
        Vec<(&'static str, Content)>,
    ),
}

impl Content {
    pub(crate) fn as_str(&self) -> Option<&str> { unreachable!() 





}
}

impl Serialize for Content {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    { unreachable!() 






































































}
}

pub(crate) struct ContentSerializer<E> {
    is_human_readable: bool,
    error: PhantomData<E>,
}

impl<E> ContentSerializer<E> {
    pub(crate) fn new(is_human_readable: bool) -> Self { unreachable!() 




}
}

impl<E> Default for ContentSerializer<E> {
    fn default() -> Self { unreachable!() 

}
}

impl<E> Serializer for ContentSerializer<E>
where
    E: SerError,
{
    type Ok = Content;
    type Error = E;

    type SerializeSeq = SeqSerialize<E>;
    type SerializeTuple = TupleSerialize<E>;
    type SerializeTupleStruct = TupleStructSerialize<E>;
    type SerializeTupleVariant = TupleVariantSerialize<E>;
    type SerializeMap = MapSerialize<E>;
    type SerializeStruct = StructSerialize<E>;
    type SerializeStructVariant = StructVariantSerialize<E>;

    fn is_human_readable(&self) -> bool { unreachable!() 

}

    fn serialize_bool(self, v: bool) -> Result<Content, E> { unreachable!() 

}

    fn serialize_i8(self, v: i8) -> Result<Content, E> { unreachable!() 

}

    fn serialize_i16(self, v: i16) -> Result<Content, E> { unreachable!() 

}

    fn serialize_i32(self, v: i32) -> Result<Content, E> { unreachable!() 

}

    fn serialize_i64(self, v: i64) -> Result<Content, E> { unreachable!() 

}

    fn serialize_i128(self, v: i128) -> Result<Content, E> { unreachable!() 

}

    fn serialize_u8(self, v: u8) -> Result<Content, E> { unreachable!() 

}

    fn serialize_u16(self, v: u16) -> Result<Content, E> { unreachable!() 

}

    fn serialize_u32(self, v: u32) -> Result<Content, E> { unreachable!() 

}

    fn serialize_u64(self, v: u64) -> Result<Content, E> { unreachable!() 

}

    fn serialize_u128(self, v: u128) -> Result<Content, E> { unreachable!() 

}

    fn serialize_f32(self, v: f32) -> Result<Content, E> { unreachable!() 

}

    fn serialize_f64(self, v: f64) -> Result<Content, E> { unreachable!() 

}

    fn serialize_char(self, v: char) -> Result<Content, E> { unreachable!() 

}

    fn serialize_str(self, value: &str) -> Result<Content, E> { unreachable!() 

}

    fn serialize_bytes(self, value: &[u8]) -> Result<Content, E> { unreachable!() 

}

    fn serialize_none(self) -> Result<Content, E> { unreachable!() 

}

    fn serialize_some<T>(self, value: &T) -> Result<Content, E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 

}

    fn serialize_unit(self) -> Result<Content, E> { unreachable!() 

}

    fn serialize_unit_struct(self, name: &'static str) -> Result<Content, E> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
    ) -> Result<Content, E> { unreachable!() 

}

    fn serialize_newtype_struct<T>(self, name: &'static str, value: &T) -> Result<Content, E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 




}

    fn serialize_newtype_variant<T>(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Content, E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 






}

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, E> { unreachable!() 





}

    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, E> { unreachable!() 





}

    fn serialize_tuple_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, E> { unreachable!() 






}

    fn serialize_tuple_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, E> { unreachable!() 








}

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, E> { unreachable!() 






}

    fn serialize_struct(self, name: &'static str, len: usize) -> Result<Self::SerializeStruct, E> { unreachable!() 






}

    fn serialize_struct_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, E> { unreachable!() 








}
}

pub(crate) struct SeqSerialize<E> {
    is_human_readable: bool,
    elements: Vec<Content>,
    error: PhantomData<E>,
}

impl<E> SerializeSeq for SeqSerialize<E>
where
    E: SerError,
{
    type Ok = Content;
    type Error = E;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 



}

    fn end(self) -> Result<Content, E> { unreachable!() 

}
}

pub(crate) struct TupleSerialize<E> {
    is_human_readable: bool,
    elements: Vec<Content>,
    error: PhantomData<E>,
}

impl<E> SerializeTuple for TupleSerialize<E>
where
    E: SerError,
{
    type Ok = Content;
    type Error = E;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 



}

    fn end(self) -> Result<Content, E> { unreachable!() 

}
}

pub(crate) struct TupleStructSerialize<E> {
    is_human_readable: bool,
    name: &'static str,
    fields: Vec<Content>,
    error: PhantomData<E>,
}

impl<E> SerializeTupleStruct for TupleStructSerialize<E>
where
    E: SerError,
{
    type Ok = Content;
    type Error = E;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 



}

    fn end(self) -> Result<Content, E> { unreachable!() 

}
}

pub(crate) struct TupleVariantSerialize<E> {
    is_human_readable: bool,
    name: &'static str,
    variant_index: u32,
    variant: &'static str,
    fields: Vec<Content>,
    error: PhantomData<E>,
}

impl<E> SerializeTupleVariant for TupleVariantSerialize<E>
where
    E: SerError,
{
    type Ok = Content;
    type Error = E;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 



}

    fn end(self) -> Result<Content, E> { unreachable!() 






}
}

pub(crate) struct MapSerialize<E> {
    is_human_readable: bool,
    entries: Vec<(Content, Content)>,
    key: Option<Content>,
    error: PhantomData<E>,
}

impl<E> SerializeMap for MapSerialize<E>
where
    E: SerError,
{
    type Ok = Content;
    type Error = E;

    fn serialize_key<T>(&mut self, key: &T) -> Result<(), E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 



}

    fn serialize_value<T>(&mut self, value: &T) -> Result<(), E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 







}

    fn end(self) -> Result<Content, E> { unreachable!() 

}

    fn serialize_entry<K, V>(&mut self, key: &K, value: &V) -> Result<(), E>
    where
        K: Serialize + ?Sized,
        V: Serialize + ?Sized,
    { unreachable!() 




}
}

pub(crate) struct StructSerialize<E> {
    is_human_readable: bool,
    name: &'static str,
    fields: Vec<(&'static str, Content)>,
    error: PhantomData<E>,
}

impl<E> SerializeStruct for StructSerialize<E>
where
    E: SerError,
{
    type Ok = Content;
    type Error = E;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 



}

    fn end(self) -> Result<Content, E> { unreachable!() 

}
}

pub(crate) struct StructVariantSerialize<E> {
    is_human_readable: bool,
    name: &'static str,
    variant_index: u32,
    variant: &'static str,
    fields: Vec<(&'static str, Content)>,
    error: PhantomData<E>,
}

impl<E> SerializeStructVariant for StructVariantSerialize<E>
where
    E: SerError,
{
    type Ok = Content;
    type Error = E;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), E>
    where
        T: Serialize + ?Sized,
    { unreachable!() 



}

    fn end(self) -> Result<Content, E> { unreachable!() 






}
}
