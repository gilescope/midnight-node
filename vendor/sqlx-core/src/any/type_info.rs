use std::fmt::{self, Display, Formatter};

use crate::type_info::TypeInfo;

use AnyTypeInfoKind::*;

#[derive(Debug, Clone, PartialEq)]
pub struct AnyTypeInfo {
    #[doc(hidden)]
    pub kind: AnyTypeInfoKind,
}

impl AnyTypeInfo {
    pub fn kind(&self) -> AnyTypeInfoKind { unreachable!() 

}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnyTypeInfoKind {
    Null,
    Bool,
    SmallInt,
    Integer,
    BigInt,
    Real,
    Double,
    Text,
    Blob,
}

impl TypeInfo for AnyTypeInfo {
    fn is_null(&self) -> bool { unreachable!() 

}

    fn name(&self) -> &str { unreachable!() 













}
}

impl Display for AnyTypeInfo {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl AnyTypeInfoKind {
    pub fn is_integer(&self) -> bool { unreachable!() 

}
}
