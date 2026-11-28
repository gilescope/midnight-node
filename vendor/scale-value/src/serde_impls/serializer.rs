// Copyright (C) 2022-2023 Parity Technologies (UK) Ltd. (admin@parity.io)
// This file is a part of the scale-value crate.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//         http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! This [`Serializer`] impl allows types implementing `Serialize` to be converted
//! into [`Value`]s.

use crate::prelude::*;
use crate::{Composite, Primitive, Value, ValueDef};
use serde::{
    ser::{
        SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
        SerializeTupleStruct, SerializeTupleVariant,
    },
    Serializer,
};

/// This struct implements [`Serializer`] and knows how to map from the serde data model to a [`Value`] type.
pub struct ValueSerializer;

/// An error that can occur when attempting to serialize a type into a [`Value`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SerializerError {
    /// Some custom error string.
    #[error("Custom error: {0}")]
    Custom(String),
    /// SCALE does not support floating point values, and so we'll hit this error if we try to
    /// encode any floats.
    #[error(
        "Floats do not have a SCALE compatible representation, and so cannot be serialized to Values"
    )]
    CannotSerializeFloats,
    /// SCALE encoding is only designed to map from statically known structs to bytes. We use field names
    /// to figure out this mapping between named composite types and structs, so we don't support encoding
    /// maps with non-string keys into [`Value`]s.
    #[error("Map keys must be strings or string-like")]
    MapKeyMustBeStringlike,
}

impl serde::ser::Error for SerializerError {
    fn custom<T>(msg: T) -> Self
    where
        T: core::fmt::Display,
    { unreachable!() 

}
}

macro_rules! serialize_prim {
    ($name:ident => $method:ident($ty:ident)) => {
        fn $name(self, v: $ty) -> Result<Self::Ok, Self::Error> {
            Ok(Value::$method(v.into()))
        }
    };
}

impl Serializer for ValueSerializer {
    type Ok = Value<()>;
    type Error = SerializerError;

    type SerializeSeq = UnnamedCompositeSerializer;
    type SerializeTuple = UnnamedCompositeSerializer;
    type SerializeTupleStruct = UnnamedCompositeSerializer;
    type SerializeTupleVariant = UnnamedCompositeSerializer;
    type SerializeMap = NamedCompositeSerializer;
    type SerializeStruct = NamedCompositeSerializer;
    type SerializeStructVariant = NamedCompositeSerializer;

    serialize_prim!(serialize_bool => bool(bool));
    serialize_prim!(serialize_i8 => i128(i8));
    serialize_prim!(serialize_i16 => i128(i16));
    serialize_prim!(serialize_i32 => i128(i32));
    serialize_prim!(serialize_i64 => i128(i64));
    serialize_prim!(serialize_i128 => i128(i128));
    serialize_prim!(serialize_u8 => u128(u8));
    serialize_prim!(serialize_u16 => u128(u16));
    serialize_prim!(serialize_u32 => u128(u32));
    serialize_prim!(serialize_u64 => u128(u64));
    serialize_prim!(serialize_u128 => u128(u128));
    serialize_prim!(serialize_char => char(char));

    fn serialize_f32(self, _v: f32) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
    fn serialize_f64(self, _v: f64) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> { unreachable!() 


}

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_some<T>(self, value: &T) -> Result<Self::Ok, Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 


}

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> { unreachable!() 

}

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 


}

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 


}

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> { unreachable!() 

}

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Self::Error> { unreachable!() 

}

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> { unreachable!() 

}

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> { unreachable!() 

}

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> { unreachable!() 

}

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> { unreachable!() 

}

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> { unreachable!() 

}
}

// Serializes anything that should end up as an unnamed composite value:
pub struct UnnamedCompositeSerializer {
    // Only present if the thing should be a variant:
    variant_name: Option<String>,
    values: Vec<Value<()>>,
}

impl UnnamedCompositeSerializer {
    fn new_composite() -> UnnamedCompositeSerializer { unreachable!() 

}

    fn new_variant(variant_name: String) -> UnnamedCompositeSerializer { unreachable!() 

}

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), SerializerError>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 



}

    fn end(self) -> Result<Value<()>, SerializerError> { unreachable!() 




}
}

impl SerializeSeq for UnnamedCompositeSerializer {
    type Ok = Value<()>;
    type Error = SerializerError;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl SerializeTuple for UnnamedCompositeSerializer {
    type Ok = Value<()>;
    type Error = SerializerError;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl SerializeTupleStruct for UnnamedCompositeSerializer {
    type Ok = Value<()>;
    type Error = SerializerError;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl SerializeTupleVariant for UnnamedCompositeSerializer {
    type Ok = Value<()>;
    type Error = SerializerError;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

// Serializes things into named composite types.
pub struct NamedCompositeSerializer {
    // Only present if the thing should be a variant:
    variant_name: Option<String>,
    values: Vec<(String, Value<()>)>,
    key: Option<String>,
}

impl NamedCompositeSerializer {
    fn new_composite() -> Self { unreachable!() 

}

    fn new_variant(variant_name: String) -> Self { unreachable!() 

}

    fn serialize_field<T>(&mut self, key: &str, value: &T) -> Result<(), SerializerError>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 




}

    fn end(self) -> Result<Value<()>, SerializerError> { unreachable!() 




}
}

impl SerializeMap for NamedCompositeSerializer {
    type Ok = Value<()>;
    type Error = SerializerError;

    fn serialize_key<T>(&mut self, key: &T) -> Result<(), Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 











}

    fn serialize_value<T>(&mut self, value: &T) -> Result<(), Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 


}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl SerializeStruct for NamedCompositeSerializer {
    type Ok = Value<()>;
    type Error = SerializerError;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl SerializeStructVariant for NamedCompositeSerializer {
    type Ok = Value<()>;
    type Error = SerializerError;

    fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
    where
        T: serde::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{value, Value};
    use core::fmt::Debug;
    use serde::{Deserialize, Serialize};

    // Make sure that things can serialize and deserialize back losslessly.
    fn assert_ser_de<T: Serialize + Deserialize<'static> + Debug + PartialEq>(val: T) {
        let actual = val.serialize(ValueSerializer).expect("can serialize");
        let actual = T::deserialize(actual).expect("can deserialize again");
        assert_eq!(val, actual, "value did not come deserialize back to the same");
    }

    // Make sure that things can serialize and deserialize back losslessly and to the expected Value.
    fn assert_ser_de_eq<T: Serialize + Deserialize<'static> + Debug + PartialEq>(
        val: T,
        value: Value<()>,
    ) {
        // serialize and compare:
        let actual = val.serialize(ValueSerializer).expect("can serialize");
        assert_eq!(value, actual, "serializing mismatch");
        // deserialize back and check we get the same thing back out:
        let actual = T::deserialize(actual).expect("can deserialize again");
        assert_eq!(val, actual, "deserialing mismatch");
    }

    #[test]
    fn ser_de_primitives() {
        assert_ser_de_eq(123u8, Value::u128(123));
        assert_ser_de_eq(123u16, Value::u128(123));
        assert_ser_de_eq(123u32, Value::u128(123));
        assert_ser_de_eq(123u64, Value::u128(123));
        assert_ser_de_eq(123u128, Value::u128(123));

        assert_ser_de_eq(123i8, Value::i128(123));
        assert_ser_de_eq(123i16, Value::i128(123));
        assert_ser_de_eq(123i32, Value::i128(123));
        assert_ser_de_eq(123i64, Value::i128(123));
        assert_ser_de_eq(123i128, Value::i128(123));

        assert_ser_de_eq(true, Value::bool(true));
        assert_ser_de_eq(false, Value::bool(false));

        assert_ser_de_eq("hello".to_string(), Value::string("hello"));
        assert_ser_de_eq('a', Value::char('a'));
    }

    #[test]
    fn ser_de_optionals() {
        assert_ser_de_eq(Some(123u8), value!(Some(123u8)));
        assert_ser_de_eq(None as Option<u8>, value!(None()));
    }

    #[test]
    fn ser_de_unit_struct() {
        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        struct Foo;

        assert_ser_de_eq(Foo, value!(()));
    }

    #[test]
    fn ser_de_named_struct() {
        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        struct Foo {
            a: u8,
            b: bool,
        }

        let val = value!({a: 123u8, b: true});
        assert_ser_de_eq(Foo { a: 123, b: true }, val);
    }

    #[test]
    fn ser_de_tuple_struct() {
        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        struct Foo(u8, bool);

        let val = value!((123u8, true));
        assert_ser_de_eq(Foo(123, true), val);
    }

    #[test]
    fn ser_de_sequences() {
        assert_ser_de_eq(vec![1, 2, 3, 4, 5u8], value!((1u8, 2u8, 3u8, 4u8, 5u8)));
        assert_ser_de_eq([1, 2, 3, 4, 5u8], value!((1u8, 2u8, 3u8, 4u8, 5u8)));

        assert_ser_de_eq((1u8, true, 'a', "hello".to_string()), value!((1u8, true, 'a', "hello")));
    }

    #[test]
    fn ser_de_variants() {
        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        enum Foo {
            A(bool, u8),
            B,
            C { hello: String, value: i64 },
        }

        assert_ser_de_eq(Foo::A(true, 123), value!(A(true, 123u8)));
        assert_ser_de_eq(Foo::B, value!(B()));
        assert_ser_de_eq(
            Foo::C { hello: "World".to_string(), value: 123 },
            value!(C { hello: "World", value: 123 }),
        );
    }

    #[test]
    fn ser_de_maps() {
        use alloc::collections::BTreeMap;

        let m = {
            let mut m = BTreeMap::new();
            m.insert("a".to_string(), 1u8);
            m.insert("b".to_string(), 2u8);
            m.insert("c".to_string(), 3u8);
            m
        };
        assert_ser_de(m);

        // chars as keys are fine, too:
        let m = {
            let mut m = BTreeMap::new();
            m.insert('a', 1u8);
            m.insert('b', 2u8);
            m.insert('c', 3u8);
            m
        };
        assert_ser_de(m);
    }
}
