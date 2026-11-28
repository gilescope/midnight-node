use crate::SchemaGenerator;
use crate::{json_schema, JsonSchema, Schema};
use alloc::borrow::Cow;

impl JsonSchema for core::time::Duration {
    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 








}
}

#[cfg(feature = "std")]
impl JsonSchema for std::time::SystemTime {
    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 








}
}
