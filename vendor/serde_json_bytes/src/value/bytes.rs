use crate::{bytestring::ByteString, map::Map, value::Value};
use bytes::Bytes;
use serde::de::SeqAccess;
use serde::de::{DeserializeSeed, Deserializer, MapAccess, Visitor};
use serde_json::Number;
use std::fmt;

impl Value {
    pub fn from_bytes(data: Bytes) -> Result<Value, serde_json::Error> { unreachable!() 



}

    pub fn to_bytes(&self) -> Bytes { unreachable!() 

}
}

/// The [`DeserializeSeed`] implementation that returns [`Value`].
///
/// Can be used in `DeserializeSeed` implementations for types that contain `Value`.
#[derive(Clone, Copy)]
pub struct BytesSeed<'data> {
    bytes: &'data Bytes,
}

impl<'data> BytesSeed<'data> {
    pub const fn new(bytes: &'data Bytes) -> Self {
        BytesSeed { bytes }
    }
}

impl<'de, 'data> DeserializeSeed<'de> for BytesSeed<'data> {
    type Value = Value;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    { unreachable!() 

}
}

impl<'de, 'data> Visitor<'de> for BytesSeed<'data> {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}

    #[inline]
    fn visit_bool<E>(self, value: bool) -> Result<Value, E> { unreachable!() 

}

    #[inline]
    fn visit_i64<E>(self, value: i64) -> Result<Value, E> { unreachable!() 

}

    #[inline]
    fn visit_u64<E>(self, value: u64) -> Result<Value, E> { unreachable!() 

}

    #[inline]
    fn visit_f64<E>(self, value: f64) -> Result<Value, E> { unreachable!() 

}

    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<Value, E>
    where
        E: serde::de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_string<E>(self, value: String) -> Result<Value, E>
    where
        E: serde::de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_none<E>(self) -> Result<Value, E> { unreachable!() 

}

    #[inline]
    fn visit_some<D>(self, deserializer: D) -> Result<Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    { unreachable!() 

}

    #[inline]
    fn visit_unit<E>(self) -> Result<Value, E> { unreachable!() 

}

    #[inline]
    fn visit_seq<V>(self, mut visitor: V) -> Result<Value, V::Error>
    where
        V: SeqAccess<'de>,
    { unreachable!() 







}

    fn visit_map<V>(self, mut visitor: V) -> Result<Value, V::Error>
    where
        V: MapAccess<'de>,
    { unreachable!() 















}
}

/// A [`DeserializeSeed`] implementation that returns [`ByteString`].
///
/// Can be used in `DeserializeSeed` implementations for types that contain `ByteString`.
#[derive(Clone, Copy)]
pub struct ByteStringSeed<'data> {
    bytes: &'data Bytes,
}

impl<'data> ByteStringSeed<'data> {
    pub const fn new(bytes: &'data Bytes) -> Self {
        ByteStringSeed { bytes }
    }
}

impl<'de, 'data> DeserializeSeed<'de> for ByteStringSeed<'data> {
    type Value = ByteString;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    { unreachable!() 

}
}

impl<'de, 'data> Visitor<'de> for ByteStringSeed<'data> {
    type Value = ByteString;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}

    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    { unreachable!() 

}
}
