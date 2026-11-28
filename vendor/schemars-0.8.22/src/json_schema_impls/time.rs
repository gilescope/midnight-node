use crate::r#gen::SchemaGenerator;
use crate::schema::*;
use crate::JsonSchema;
use std::borrow::Cow;
use std::time::{Duration, SystemTime};

impl JsonSchema for Duration {
    fn schema_name() -> String { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 












}
}

impl JsonSchema for SystemTime {
    fn schema_name() -> String { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 














}
}
