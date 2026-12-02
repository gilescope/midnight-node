//! Wrapper object for encoding reference types.
// TODO(tarcieri): replace with blanket impls of `Encode(Value)` for reference types?

use crate::{Encode, EncodeValue, Length, Result, Tag, Tagged, ValueOrd, Writer};
use core::cmp::Ordering;

/// Reference encoder: wrapper type which impls `Encode` for any reference to a
/// type which impls the same.
pub struct EncodeRef<'a, T>(pub &'a T);

impl<'a, T> AsRef<T> for EncodeRef<'a, T> {
    fn as_ref(&self) -> &T { unreachable!() 

}
}

impl<'a, T> Encode for EncodeRef<'a, T>
where
    T: Encode,
{
    fn encoded_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 

}
}

/// Reference value encoder: wrapper type which impls `EncodeValue` and `Tagged`
/// for any reference type which impls the same.
///
/// By virtue of the blanket impl, this type also impls `Encode`.
pub struct EncodeValueRef<'a, T>(pub &'a T);

impl<'a, T> AsRef<T> for EncodeValueRef<'a, T> {
    fn as_ref(&self) -> &T { unreachable!() 

}
}

impl<'a, T> EncodeValue for EncodeValueRef<'a, T>
where
    T: EncodeValue,
{
    fn value_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 

}
}

impl<'a, T> Tagged for EncodeValueRef<'a, T>
where
    T: Tagged,
{
    fn tag(&self) -> Tag { unreachable!() 

}
}

impl<'a, T> ValueOrd for EncodeValueRef<'a, T>
where
    T: ValueOrd,
{
    fn value_cmp(&self, other: &Self) -> Result<Ordering> { unreachable!() 

}
}
