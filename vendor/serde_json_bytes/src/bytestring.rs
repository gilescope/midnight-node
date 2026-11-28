use std::{borrow::Borrow, fmt, hash};

use bytes::Bytes;
use serde::{
    de::{Error, Visitor},
    Deserialize, Deserializer, Serialize,
};

#[derive(Clone, Eq, PartialEq, PartialOrd, Ord)]
pub struct ByteString(Bytes);

/// read only string backed by a `Bytes` buffer
impl ByteString {
    /// will panic if `string` is not contained in `origin`
    pub(crate) fn new(origin: &Bytes, string: &str) -> Self { unreachable!() 

}

    pub fn as_str(&self) -> &str { unreachable!() 


}

    pub const fn inner(&self) -> &Bytes {
        &self.0
    }
}

impl From<String> for ByteString {
    fn from(s: String) -> Self { unreachable!() 

}
}

impl From<&str> for ByteString {
    fn from(s: &str) -> Self { unreachable!() 

}
}

impl PartialEq<ByteString> for String {
    fn eq(&self, other: &ByteString) -> bool { unreachable!() 

}
}

impl Borrow<str> for ByteString {
    fn borrow(&self) -> &str { unreachable!() 

}
}

impl std::fmt::Debug for ByteString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl hash::Hash for ByteString {
    fn hash<H: hash::Hasher>(&self, hasher: &mut H) { unreachable!() 

}
}

struct ByteStringVisitor;

impl<'de> Visitor<'de> for ByteStringVisitor {
    type Value = ByteString;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    { unreachable!() 

}

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
    where
        E: Error,
    { unreachable!() 

}
}

impl<'de> Deserialize<'de> for ByteString {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    { unreachable!() 

}
}

impl Serialize for ByteString {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    { unreachable!() 

}
}
