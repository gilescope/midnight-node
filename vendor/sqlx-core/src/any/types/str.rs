use crate::any::types::str;
use crate::any::{Any, AnyTypeInfo, AnyTypeInfoKind, AnyValueKind};
use crate::database::Database;
use crate::decode::Decode;
use crate::encode::{Encode, IsNull};
use crate::error::BoxDynError;
use crate::types::Type;
use std::borrow::Cow;

impl Type<Any> for str {
    fn type_info() -> AnyTypeInfo { unreachable!() 



}
}

impl<'a> Encode<'a, Any> for &'a str {
    fn encode(self, buf: &mut <Any as Database>::ArgumentBuffer<'a>) -> Result<IsNull, BoxDynError>
    where
        Self: Sized,
    { unreachable!() 


}

    fn encode_by_ref(
        &self,
        buf: &mut <Any as Database>::ArgumentBuffer<'a>,
    ) -> Result<IsNull, BoxDynError> { unreachable!() 

}
}

impl<'a> Decode<'a, Any> for &'a str {
    fn decode(value: <Any as Database>::ValueRef<'a>) -> Result<Self, BoxDynError> { unreachable!() 









}
}

impl Type<Any> for String {
    fn type_info() -> AnyTypeInfo { unreachable!() 

}
}

impl<'q> Encode<'q, Any> for String {
    fn encode_by_ref(
        &self,
        buf: &mut <Any as Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> { unreachable!() 


}
}

impl<'r> Decode<'r, Any> for String {
    fn decode(value: <Any as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> { unreachable!() 




}
}
