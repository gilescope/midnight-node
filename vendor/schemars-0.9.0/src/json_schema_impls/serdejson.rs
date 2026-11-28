use crate::SchemaGenerator;
use crate::_alloc_prelude::*;
use crate::{json_schema, JsonSchema, Schema};
use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use serde_json::{Map, Number, Value};

impl JsonSchema for Value {
    inline_schema!();

    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(_: &mut SchemaGenerator) -> Schema { unreachable!() 

}
}

forward_impl!(Map<String, Value> => BTreeMap<String, Value>);

impl JsonSchema for Number {
    inline_schema!();

    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(_: &mut SchemaGenerator) -> Schema { unreachable!() 



}
}

#[cfg(feature = "raw_value")]
forward_impl!(serde_json::value::RawValue => Value);
