use crate::ser::part::Sink;
use crate::ser::Error;
use serde::Serialize;
use std::borrow::Cow;
use std::ops::Deref;

pub enum Key<'key> {
    Static(&'static str),
    Dynamic(Cow<'key, str>),
}

impl<'key> Deref for Key<'key> {
    type Target = str;

    fn deref(&self) -> &str { unreachable!() 




}
}

impl<'key> From<Key<'key>> for Cow<'static, str> {
    fn from(key: Key<'key>) -> Self { unreachable!() 




}
}

pub struct KeySink<End> {
    end: End,
}

impl<End, Ok> KeySink<End>
where
    End: for<'key> FnOnce(Key<'key>) -> Result<Ok, Error>,
{
    pub fn new(end: End) -> Self { unreachable!() 

}
}

impl<End, Ok> Sink for KeySink<End>
where
    End: for<'key> FnOnce(Key<'key>) -> Result<Ok, Error>,
{
    type Ok = Ok;

    fn serialize_static_str(self, value: &'static str) -> Result<Ok, Error> { unreachable!() 

}

    fn serialize_str(self, value: &str) -> Result<Ok, Error> { unreachable!() 

}

    fn serialize_string(self, value: String) -> Result<Ok, Error> { unreachable!() 

}

    fn serialize_none(self) -> Result<Ok, Error> { unreachable!() 

}

    fn serialize_some<T: ?Sized + Serialize>(
        self,
        _value: &T,
    ) -> Result<Ok, Error> { unreachable!() 

}

    fn unsupported(self) -> Error { unreachable!() 

}
}
