use crate::ser::key::KeySink;
use crate::ser::part::PartSerializer;
use crate::ser::value::ValueSink;
use crate::ser::Error;
use form_urlencoded::Serializer as UrlEncodedSerializer;
use form_urlencoded::Target as UrlEncodedTarget;
use serde::ser;
use std::borrow::Cow;
use std::mem;

pub struct PairSerializer<'input, 'target, Target: UrlEncodedTarget> {
    urlencoder: &'target mut UrlEncodedSerializer<'input, Target>,
    state: PairState,
}

impl<'input, 'target, Target> PairSerializer<'input, 'target, Target>
where
    Target: 'target + UrlEncodedTarget,
{
    pub fn new(
        urlencoder: &'target mut UrlEncodedSerializer<'input, Target>,
    ) -> Self { unreachable!() 




}
}

impl<'input, 'target, Target> ser::Serializer
    for PairSerializer<'input, 'target, Target>
where
    Target: 'target + UrlEncodedTarget,
{
    type Ok = ();
    type Error = Error;
    type SerializeSeq = ser::Impossible<(), Error>;
    type SerializeTuple = Self;
    type SerializeTupleStruct = ser::Impossible<(), Error>;
    type SerializeTupleVariant = ser::Impossible<(), Error>;
    type SerializeMap = ser::Impossible<(), Error>;
    type SerializeStruct = ser::Impossible<(), Error>;
    type SerializeStructVariant = ser::Impossible<(), Error>;

    fn serialize_bool(self, _v: bool) -> Result<(), Error> { unreachable!() 

}

    fn serialize_i8(self, _v: i8) -> Result<(), Error> { unreachable!() 

}

    fn serialize_i16(self, _v: i16) -> Result<(), Error> { unreachable!() 

}

    fn serialize_i32(self, _v: i32) -> Result<(), Error> { unreachable!() 

}

    fn serialize_i64(self, _v: i64) -> Result<(), Error> { unreachable!() 

}

    fn serialize_u8(self, _v: u8) -> Result<(), Error> { unreachable!() 

}

    fn serialize_u16(self, _v: u16) -> Result<(), Error> { unreachable!() 

}

    fn serialize_u32(self, _v: u32) -> Result<(), Error> { unreachable!() 

}

    fn serialize_u64(self, _v: u64) -> Result<(), Error> { unreachable!() 

}

    fn serialize_f32(self, _v: f32) -> Result<(), Error> { unreachable!() 

}

    fn serialize_f64(self, _v: f64) -> Result<(), Error> { unreachable!() 

}

    fn serialize_char(self, _v: char) -> Result<(), Error> { unreachable!() 

}

    fn serialize_str(self, _value: &str) -> Result<(), Error> { unreachable!() 

}

    fn serialize_bytes(self, _value: &[u8]) -> Result<(), Error> { unreachable!() 

}

    fn serialize_unit(self) -> Result<(), Error> { unreachable!() 

}

    fn serialize_unit_struct(self, _name: &'static str) -> Result<(), Error> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
    ) -> Result<(), Error> { unreachable!() 

}

    fn serialize_newtype_struct<T: ?Sized + ser::Serialize>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<(), Error> { unreachable!() 

}

    fn serialize_newtype_variant<T: ?Sized + ser::Serialize>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<(), Error> { unreachable!() 

}

    fn serialize_none(self) -> Result<(), Error> { unreachable!() 

}

    fn serialize_some<T: ?Sized + ser::Serialize>(
        self,
        value: &T,
    ) -> Result<(), Error> { unreachable!() 

}

    fn serialize_seq(
        self,
        _len: Option<usize>,
    ) -> Result<Self::SerializeSeq, Error> { unreachable!() 

}

    fn serialize_tuple(self, len: usize) -> Result<Self, Error> { unreachable!() 





}

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Error> { unreachable!() 

}

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Error> { unreachable!() 

}

    fn serialize_map(
        self,
        _len: Option<usize>,
    ) -> Result<Self::SerializeMap, Error> { unreachable!() 

}

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Error> { unreachable!() 

}

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Error> { unreachable!() 

}
}

impl<'input, 'target, Target> ser::SerializeTuple
    for PairSerializer<'input, 'target, Target>
where
    Target: 'target + UrlEncodedTarget,
{
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: ?Sized + ser::Serialize>(
        &mut self,
        value: &T,
    ) -> Result<(), Error> { unreachable!() 
























}

    fn end(self) -> Result<(), Error> { unreachable!() 





}
}

enum PairState {
    WaitingForKey,
    WaitingForValue { key: Cow<'static, str> },
    Done,
}

impl Error {
    fn done() -> Self { unreachable!() 

}

    fn not_done() -> Self { unreachable!() 

}

    fn unsupported_pair() -> Self { unreachable!() 

}
}
