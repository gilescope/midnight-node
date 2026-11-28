use core::fmt::Write as _;

use toml_writer::TomlWrite as _;

use super::Error;
use super::Style;
use crate::alloc_prelude::*;

#[doc(hidden)]
pub struct SerializeValueArray<'d> {
    dst: &'d mut String,
    seen_value: bool,
    style: Style,
    len: Option<usize>,
}

impl<'d> SerializeValueArray<'d> {
    pub(crate) fn seq(
        dst: &'d mut String,
        style: Style,
        len: Option<usize>,
    ) -> Result<Self, Error> { unreachable!() 







}

    fn end(self) -> Result<&'d mut String, Error> { unreachable!() 





}

    fn multiline_array(&self) -> bool { unreachable!() 

}
}

impl<'d> serde_core::ser::SerializeSeq for SerializeValueArray<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 















}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl<'d> serde_core::ser::SerializeTuple for SerializeValueArray<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<(), Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

impl<'d> serde_core::ser::SerializeTupleStruct for SerializeValueArray<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 

}
}

pub struct SerializeTupleVariant<'d> {
    inner: SerializeValueArray<'d>,
}

impl<'d> SerializeTupleVariant<'d> {
    pub(crate) fn tuple(
        dst: &'d mut String,
        variant: &'static str,
        len: usize,
        style: Style,
    ) -> Result<Self, Error> { unreachable!() 









}
}

impl<'d> serde_core::ser::SerializeTupleVariant for SerializeTupleVariant<'d> {
    type Ok = &'d mut String;
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<(), Error>
    where
        T: serde_core::ser::Serialize + ?Sized,
    { unreachable!() 

}

    fn end(self) -> Result<Self::Ok, Self::Error> { unreachable!() 




}
}
