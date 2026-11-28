use crate::any::{Any, AnyTypeInfo, AnyTypeInfoKind, AnyValueKind};
use crate::database::Database;
use crate::decode::Decode;
use crate::encode::{Encode, IsNull};
use crate::error::BoxDynError;
use crate::types::Type;
use std::borrow::Cow;

impl Type<Any> for [u8] {
    fn type_info() -> AnyTypeInfo { unreachable!() 



}
}

impl<'q> Encode<'q, Any> for &'q [u8] {
    fn encode_by_ref(
        &self,
        buf: &mut <Any as Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> { unreachable!() 


}
}

impl<'r> Decode<'r, Any> for &'r [u8] {
    fn decode(value: <Any as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> { unreachable!() 









}
}

impl Type<Any> for Vec<u8> {
    fn type_info() -> AnyTypeInfo { unreachable!() 

}
}

impl<'q> Encode<'q, Any> for Vec<u8> {
    fn encode_by_ref(
        &self,
        buf: &mut <Any as Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> { unreachable!() 


}
}

impl<'r> Decode<'r, Any> for Vec<u8> {
    fn decode(value: <Any as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> { unreachable!() 




}
}
