use crate::ser::Error;
use serde::ser;
use std::str;

pub struct PartSerializer<S> {
    sink: S,
}

impl<S: Sink> PartSerializer<S> {
    pub fn new(sink: S) -> Self { unreachable!() 

}
}

pub trait Sink: Sized {
    type Ok;

    fn serialize_static_str(
        self,
        value: &'static str,
    ) -> Result<Self::Ok, Error>;

    fn serialize_str(self, value: &str) -> Result<Self::Ok, Error>;
    fn serialize_string(self, value: String) -> Result<Self::Ok, Error>;
    fn serialize_none(self) -> Result<Self::Ok, Error>;

    fn serialize_some<T: ?Sized + ser::Serialize>(
        self,
        value: &T,
    ) -> Result<Self::Ok, Error>;

    fn unsupported(self) -> Error;
}


impl<S: Sink> PartSerializer<S> {

}
