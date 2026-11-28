use crate::SchemaGenerator;
use crate::_alloc_prelude::*;
use crate::_private::allow_null;
use crate::{json_schema, JsonSchema, Schema};
use alloc::borrow::Cow;
use core::ops::{Bound, Range, RangeInclusive};

impl<T: JsonSchema> JsonSchema for Option<T> {
    inline_schema!();

    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 





}

    fn _schemars_private_non_optional_json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 

}

    fn _schemars_private_is_option() -> bool { unreachable!() 

}
}

impl<T: JsonSchema, E: JsonSchema> JsonSchema for Result<T, E> {
    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 


















}
}

impl<T: JsonSchema> JsonSchema for Bound<T> {
    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 






















}
}

impl<T: JsonSchema> JsonSchema for Range<T> {
    fn schema_name() -> Cow<'static, str> { unreachable!() 

}

    fn schema_id() -> Cow<'static, str> { unreachable!() 

}

    fn json_schema(generator: &mut SchemaGenerator) -> Schema { unreachable!() 









}
}

forward_impl!((<T: JsonSchema> JsonSchema for RangeInclusive<T>) => Range<T>);

forward_impl!((<T: ?Sized> JsonSchema for core::marker::PhantomData<T>) => ());

forward_impl!((<'a> JsonSchema for core::fmt::Arguments<'a>) => String);
