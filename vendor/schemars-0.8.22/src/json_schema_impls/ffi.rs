use crate::r#gen::SchemaGenerator;
use crate::schema::*;
use crate::JsonSchema;
use std::borrow::Cow;
use std::ffi::{CStr, CString, OsStr, OsString};

impl JsonSchema for OsString {
    fn schema_name() -> String { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 





















}
}

forward_impl!(OsStr => OsString);

forward_impl!(CString => Vec<u8>);
forward_impl!(CStr => Vec<u8>);
