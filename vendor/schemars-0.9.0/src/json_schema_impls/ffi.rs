use crate::SchemaGenerator;
use crate::_alloc_prelude::*;
use crate::{json_schema, JsonSchema, Schema};
use alloc::borrow::Cow;
use serde_json::json;
use std::ffi::{CStr, CString, OsStr, OsString};

impl JsonSchema for OsString {
    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 


















}
}

forward_impl!(OsStr => OsString);

impl JsonSchema for CString {
    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 














}
}

forward_impl!(CStr => CString);
