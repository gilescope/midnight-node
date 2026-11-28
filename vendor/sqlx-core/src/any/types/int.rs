use crate::any::{Any, AnyTypeInfo, AnyTypeInfoKind, AnyValueKind};
use crate::database::Database;
use crate::decode::Decode;
use crate::encode::{Encode, IsNull};
use crate::error::BoxDynError;
use crate::types::Type;

impl Type<Any> for i16 {
    fn type_info() -> AnyTypeInfo { unreachable!() 



}

    fn compatible(ty: &AnyTypeInfo) -> bool { unreachable!() 

}
}

impl<'q> Encode<'q, Any> for i16 {
    fn encode_by_ref(
        &self,
        buf: &mut <Any as Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> { unreachable!() 


}
}

impl<'r> Decode<'r, Any> for i16 {
    fn decode(value: <Any as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> { unreachable!() 

}
}

impl Type<Any> for i32 {
    fn type_info() -> AnyTypeInfo { unreachable!() 



}

    fn compatible(ty: &AnyTypeInfo) -> bool { unreachable!() 

}
}

impl<'q> Encode<'q, Any> for i32 {
    fn encode_by_ref(
        &self,
        buf: &mut <Any as Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> { unreachable!() 


}
}

impl<'r> Decode<'r, Any> for i32 {
    fn decode(value: <Any as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> { unreachable!() 

}
}

impl Type<Any> for i64 {
    fn type_info() -> AnyTypeInfo { unreachable!() 



}

    fn compatible(ty: &AnyTypeInfo) -> bool { unreachable!() 

}
}

impl<'q> Encode<'q, Any> for i64 {
    fn encode_by_ref(
        &self,
        buf: &mut <Any as Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> { unreachable!() 


}
}

impl<'r> Decode<'r, Any> for i64 {
    fn decode(value: <Any as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> { unreachable!() 

}
}
