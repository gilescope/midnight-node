//! ASN.1 `OPTIONAL` as mapped to Rust's `Option` type

use crate::{Choice, Decode, DerOrd, Encode, Length, Reader, Result, Tag, Writer};
use core::cmp::Ordering;

impl<'a, T> Decode<'a> for Option<T>
where
    T: Choice<'a>, // NOTE: all `Decode + Tagged` types receive a blanket `Choice` impl
{
    fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Option<T>> { unreachable!() 







}
}

impl<T> DerOrd for Option<T>
where
    T: DerOrd,
{
    fn der_cmp(&self, other: &Self) -> Result<Ordering> { unreachable!() 







}
}

impl<T> Encode for Option<T>
where
    T: Encode,
{
    fn encoded_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 

}
}

impl<T> Encode for &Option<T>
where
    T: Encode,
{
    fn encoded_len(&self) -> Result<Length> { unreachable!() 




}

    fn encode(&self, encoder: &mut impl Writer) -> Result<()> { unreachable!() 




}
}
