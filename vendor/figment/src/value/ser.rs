use serde::{ser, Serialize, Serializer};

use crate::error::{Error, Kind};
use crate::value::{Value, Dict, Num, Empty};

type Result<T> = std::result::Result<T, Error>;

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, ser: S) -> std::result::Result<S::Ok, S::Error> { unreachable!() 

























}
}

impl Serialize for Num {
    fn serialize<S: Serializer>(&self, ser: S) -> std::result::Result<S::Ok, S::Error> { unreachable!() 
















}
}

impl Serialize for Empty {
    fn serialize<S: Serializer>(&self, ser: S) -> std::result::Result<S::Ok, S::Error> { unreachable!() 




}
}

pub struct ValueSerializer;

macro_rules! serialize_fn {
    ($name:ident: $T:ty => $V:path) => (
        fn $name(self, v: $T) -> Result<Self::Ok> { Ok(v.into()) }
    )
}

pub struct SeqSerializer {
    tag: Option<&'static str>,
    sequence: Vec<Value>
}

pub struct MapSerializer {
    tag: Option<&'static str>,
    keys: Vec<String>,
    values: Vec<Value>
}

impl Serializer for ValueSerializer {
    type Ok = Value;
    type Error = Error;

    type SerializeSeq = SeqSerializer;
    type SerializeTuple = SeqSerializer;
    type SerializeTupleStruct = SeqSerializer;
    type SerializeTupleVariant = SeqSerializer;
    type SerializeMap = MapSerializer;
    type SerializeStruct = MapSerializer;
    type SerializeStructVariant = MapSerializer;

    serialize_fn!(serialize_bool: bool => Value::Bool);
    serialize_fn!(serialize_char: char => Value::Char);
    serialize_fn!(serialize_str: &str => Value::String);

    serialize_fn!(serialize_i8: i8 => Num::I8);
    serialize_fn!(serialize_i16: i16 => Num::I16);
    serialize_fn!(serialize_i32: i32 => Num::I32);
    serialize_fn!(serialize_i64: i64 => Num::I64);
    serialize_fn!(serialize_i128: i128 => Num::I128);

    serialize_fn!(serialize_u8: u8 => Num::U8);
    serialize_fn!(serialize_u16: u16 => Num::U16);
    serialize_fn!(serialize_u32: u32 => Num::U32);
    serialize_fn!(serialize_u64: u64 => Num::U64);
    serialize_fn!(serialize_u128: u128 => Num::U128);

    serialize_fn!(serialize_f32: f32 => Num::F32);
    serialize_fn!(serialize_f64: f64 => Num::F64);

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok> { unreachable!() 







}

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq> { unreachable!() 

}

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap> { unreachable!() 

}

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct> { unreachable!() 

}

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant> { unreachable!() 

}

    fn serialize_some<T: ?Sized>(self, value: &T) -> Result<Self::Ok>
        where T: Serialize
    { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_newtype_struct<T: ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Self::Ok>
        where T: Serialize
    { unreachable!() 

}

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Self::Ok> { unreachable!() 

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

    fn serialize_none(self) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_unit(self) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok> { unreachable!() 

}

}

impl SeqSerializer {
    pub fn new(tag: Option<&'static str>, len: Option<usize>) -> Self { unreachable!() 




}
}

impl<'a> ser::SerializeSeq for SeqSerializer {
    type Ok = Value;
    type Error = Error;

    fn serialize_element<T: ?Sized>(&mut self, value: &T) -> Result<()>
        where T: Serialize
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 





}
}

impl<'a> ser::SerializeTuple for SeqSerializer {
    type Ok = Value;
    type Error = Error;

    fn serialize_element<T: ?Sized>(&mut self, value: &T) -> Result<()>
        where T: Serialize
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

// Same thing but for tuple structs.
impl<'a> ser::SerializeTupleStruct for SeqSerializer {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T: ?Sized>(&mut self, value: &T) -> Result<()>
        where T: Serialize
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl<'a> ser::SerializeTupleVariant for SeqSerializer {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T: ?Sized>(&mut self, value: &T) -> Result<()>
        where T: Serialize
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl MapSerializer {
    pub fn new(tag: Option<&'static str>, len: Option<usize>) -> Self { unreachable!() 





}
}

impl<'a> ser::SerializeMap for MapSerializer {
    type Ok = Value;
    type Error = Error;

    fn serialize_key<T: ?Sized>(&mut self, key: &T) -> Result<()>
        where T: Serialize
    { unreachable!() 






}

    fn serialize_value<T: ?Sized>(&mut self, value: &T) -> Result<()>
        where T: Serialize
    { unreachable!() 


}

    fn end(self) -> Result<Self::Ok> { unreachable!() 






}
}

impl<'a> ser::SerializeStruct for MapSerializer {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T: ?Sized>(&mut self, key: &'static str, value: &T) -> Result<()>
        where T: Serialize
    { unreachable!() 


}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl<'a> ser::SerializeStructVariant for MapSerializer {
    type Ok = Value;
    type Error = Error;

    fn serialize_field<T: ?Sized>(&mut self, key: &'static str, value: &T) -> Result<()>
        where T: Serialize
    { unreachable!() 


}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}
