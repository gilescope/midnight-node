use std::fmt::Display;
use std::fmt::Write as _;

use serde::ser;

use crate::error::{ConfigError, Result};
use crate::value::{Value, ValueKind};
use crate::Config;

#[derive(Default, Debug)]
pub struct ConfigSerializer {
    keys: Vec<SerKey>,
    pub output: Config,
}

#[derive(Debug)]
enum SerKey {
    Named(String),
    Seq(usize),
}

/// An uninhabited type: no values like this can ever exist!
pub(crate) enum Unreachable {}

/// Serializer for numbered sequences
///
/// This wrapper is present when we are outputting a sequence (numbered indices).
/// Making this a separate type centralises the handling of sequences
/// and ensures we don't have any call sites for `ser::SerializeSeq::serialize_element`
/// that don't do the necessary work of `SeqSerializer::new`.
///
/// Existence of this wrapper implies that `.0.keys.last()` is
/// `Some(SerKey::Seq(next_index))`.
pub struct SeqSerializer<'a>(&'a mut ConfigSerializer);

impl ConfigSerializer {
    fn serialize_primitive<T>(&mut self, value: T) -> Result<()>
    where
        T: Into<Value> + Display,
    { unreachable!() 










}

    fn make_full_key(&self) -> Result<String> { unreachable!() 
















}

    fn push_key(&mut self, key: &str) { unreachable!() 

}

    fn pop_key(&mut self) { unreachable!() 

}
}

impl<'a> ser::Serializer for &'a mut ConfigSerializer {
    type Ok = ();
    type Error = ConfigError;
    type SerializeSeq = SeqSerializer<'a>;
    type SerializeTuple = SeqSerializer<'a>;
    type SerializeTupleStruct = SeqSerializer<'a>;
    type SerializeTupleVariant = SeqSerializer<'a>;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_i8(self, v: i8) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_i16(self, v: i16) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_i32(self, v: i32) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_i64(self, v: i64) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_u8(self, v: u8) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_u16(self, v: u16) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_u32(self, v: u32) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_u64(self, v: u64) -> Result<Self::Ok> { unreachable!() 









}

    fn serialize_f32(self, v: f32) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_f64(self, v: f64) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_char(self, v: char) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_str(self, v: &str) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok> { unreachable!() 







}

    fn serialize_none(self) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_some<T>(self, value: &T) -> Result<Self::Ok>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_unit(self) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_newtype_struct<T>(self, _name: &'static str, value: &T) -> Result<Self::Ok>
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
    ) -> Result<Self::Ok>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 




}

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> { unreachable!() 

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

    fn serialize_struct(self, _name: &'static str, len: usize) -> Result<Self::SerializeStruct> { unreachable!() 

}

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> { unreachable!() 


}
}

impl<'a> SeqSerializer<'a> {
    fn new(inner: &'a mut ConfigSerializer) -> Result<Self> { unreachable!() 



}

    fn end(self) -> &'a mut ConfigSerializer { unreachable!() 



}
}

impl<'a> ser::SerializeSeq for SeqSerializer<'a> {
    type Ok = ();
    type Error = ConfigError;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 










}

    fn end(self) -> Result<Self::Ok> { unreachable!() 


}
}

impl<'a> ser::SerializeTuple for SeqSerializer<'a> {
    type Ok = ();
    type Error = ConfigError;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl<'a> ser::SerializeTupleStruct for SeqSerializer<'a> {
    type Ok = ();
    type Error = ConfigError;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl<'a> ser::SerializeTupleVariant for SeqSerializer<'a> {
    type Ok = ();
    type Error = ConfigError;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 



}
}

impl<'a> ser::SerializeMap for &'a mut ConfigSerializer {
    type Ok = ();
    type Error = ConfigError;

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

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl<'a> ser::SerializeStruct for &'a mut ConfigSerializer {
    type Ok = ();
    type Error = ConfigError;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 




}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl<'a> ser::SerializeStructVariant for &'a mut ConfigSerializer {
    type Ok = ();
    type Error = ConfigError;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 




}

    fn end(self) -> Result<Self::Ok> { unreachable!() 


}
}

pub(crate) struct StringKeySerializer;

/// Define `$emthod`, `serialize_foo`, taking `$type` and serialising it via [`Display`]
macro_rules! string_serialize_via_display { { $method:ident, $type:ty } => {
    fn $method(self, v: $type) -> Result<Self::Ok> {
        #[allow(clippy::str_to_string)]
        Ok(v.to_string())
    }
} }

impl ser::Serializer for StringKeySerializer {
    type Ok = String;
    type Error = ConfigError;
    type SerializeSeq = Unreachable;
    type SerializeTuple = Unreachable;
    type SerializeTupleStruct = Unreachable;
    type SerializeTupleVariant = Unreachable;
    type SerializeMap = Unreachable;
    type SerializeStruct = Unreachable;
    type SerializeStructVariant = Unreachable;

    string_serialize_via_display!(serialize_bool, bool);
    string_serialize_via_display!(serialize_i8, i8);
    string_serialize_via_display!(serialize_i16, i16);
    string_serialize_via_display!(serialize_i32, i32);
    string_serialize_via_display!(serialize_i64, i64);
    string_serialize_via_display!(serialize_u8, u8);
    string_serialize_via_display!(serialize_u16, u16);
    string_serialize_via_display!(serialize_u32, u32);
    string_serialize_via_display!(serialize_u64, u64);
    string_serialize_via_display!(serialize_f32, f32);
    string_serialize_via_display!(serialize_f64, f64);
    string_serialize_via_display!(serialize_char, char);
    string_serialize_via_display!(serialize_str, &str);

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_none(self) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_some<T>(self, value: &T) -> Result<Self::Ok>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_unit(self) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_unit_struct(self, _name: &str) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        _name: &str,
        _variant_index: u32,
        variant: &str,
    ) -> Result<Self::Ok> { unreachable!() 

}

    fn serialize_newtype_struct<T>(self, _name: &str, value: &T) -> Result<Self::Ok>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_newtype_variant<T>(
        self,
        _name: &str,
        _variant_index: u32,
        _variant: &str,
        value: &T,
    ) -> Result<Self::Ok>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq> { unreachable!() 



}

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple> { unreachable!() 



}

    fn serialize_tuple_struct(self, name: &str, _len: usize) -> Result<Self::SerializeTupleStruct> { unreachable!() 



}

    fn serialize_tuple_variant(
        self,
        name: &str,
        _variant_index: u32,
        variant: &str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant> { unreachable!() 



}

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap> { unreachable!() 



}

    fn serialize_struct(self, name: &str, _len: usize) -> Result<Self::SerializeStruct> { unreachable!() 



}

    fn serialize_struct_variant(
        self,
        name: &str,
        _variant_index: u32,
        variant: &str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant> { unreachable!() 



}
}

impl ser::SerializeSeq for Unreachable {
    type Ok = String;
    type Error = ConfigError;

    fn serialize_element<T>(&mut self, _value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl ser::SerializeTuple for Unreachable {
    type Ok = String;
    type Error = ConfigError;

    fn serialize_element<T>(&mut self, _value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl ser::SerializeTupleStruct for Unreachable {
    type Ok = String;
    type Error = ConfigError;

    fn serialize_field<T>(&mut self, _value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl ser::SerializeTupleVariant for Unreachable {
    type Ok = String;
    type Error = ConfigError;

    fn serialize_field<T>(&mut self, _value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl ser::SerializeMap for Unreachable {
    type Ok = String;
    type Error = ConfigError;

    fn serialize_key<T>(&mut self, _key: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn serialize_value<T>(&mut self, _value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl ser::SerializeStruct for Unreachable {
    type Ok = String;
    type Error = ConfigError;

    fn serialize_field<T>(&mut self, _key: &'static str, _value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

impl ser::SerializeStructVariant for Unreachable {
    type Ok = String;
    type Error = ConfigError;

    fn serialize_field<T>(&mut self, _key: &'static str, _value: &T) -> Result<()>
    where
        T: ?Sized + ser::Serialize,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok> { unreachable!() 

}
}

#[cfg(test)]
mod test {
    use super::*;
    use serde::{Deserialize, Serialize};
    #[cfg(not(feature = "json5"))]
    use serde_derive::{Deserialize, Serialize};

    #[test]
    fn test_struct() {
        #[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
        struct Test {
            int: u32,
            seq: Vec<String>,
        }

        let test = Test {
            int: 1,
            seq: vec!["a".to_owned(), "b".to_owned()],
        };
        let config = Config::try_from(&test).unwrap();

        let actual: Test = config.try_deserialize().unwrap();
        assert_eq!(test, actual);
    }

    #[test]
    #[cfg(feature = "json")]
    fn test_nest() {
        let val = serde_json::json! { {
            "top": {
                "num": 1,
                "array": [2],
                "nested": [[3,4]],
                "deep": [{
                    "yes": true,
                }],
                "mixed": [
                    { "boolish": false, },
                    42,
                    ["hi"],
                    { "inner": 66 },
                    23,
                ],
            }
        } };
        let config = Config::try_from(&val).unwrap();
        let output: serde_json::Value = config.try_deserialize().unwrap();
        assert_eq!(val, output);
    }
}
