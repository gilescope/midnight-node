//! ASN.1 `OPTIONAL` as mapped to Rust's `Option` type

use crate::{Choice, Decode, DerOrd, Encode, Error, Length, Reader, Tag, Writer};
use core::cmp::Ordering;

impl<'a, T> Decode<'a> for Option<T>
where
    T: Choice<'a>, // NOTE: all `Decode + Tagged` types receive a blanket `Choice` impl
{
    type Error = T::Error;

    fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Option<T>, Self::Error> { unreachable!() 









}
}

impl<T> DerOrd for Option<T>
where
    T: DerOrd,
{
    fn der_cmp(&self, other: &Self) -> Result<Ordering, Error> { unreachable!() 







}
}

impl<T> Encode for Option<T>
where
    T: Encode,
{
    fn encoded_len(&self) -> Result<Length, Error> { unreachable!() 

}

    fn encode(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 

}
}

impl<T> Encode for &Option<T>
where
    T: Encode,
{
    fn encoded_len(&self) -> Result<Length, Error> { unreachable!() 




}

    fn encode(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 




}
}

#[cfg(test)]
mod tests {
    use crate::DerOrd;
    use core::cmp::Ordering;

    #[test]
    fn der_cmp() {
        let none: Option<u8> = None;
        assert_eq!(none.der_cmp(&None), Ok(Ordering::Equal));
        assert_eq!(none.der_cmp(&Some(0)), Ok(Ordering::Less));
        assert_eq!(Some(0u8).der_cmp(&None), Ok(Ordering::Greater));
        assert_eq!(Some(1u8).der_cmp(&Some(2)), Ok(Ordering::Less));
        assert_eq!(Some(2u8).der_cmp(&Some(2)), Ok(Ordering::Equal));
    }
}
