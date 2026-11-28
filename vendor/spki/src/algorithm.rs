//! X.509 `AlgorithmIdentifier`

use crate::{Error, Result};
use core::cmp::Ordering;
use der::{
    Decode, DecodeValue, DerOrd, Encode, EncodeValue, Header, Length, Reader, Sequence, ValueOrd,
    Writer,
    asn1::{AnyRef, Choice, ObjectIdentifier},
};

#[cfg(feature = "alloc")]
use der::asn1::Any;

/// X.509 `AlgorithmIdentifier` as defined in [RFC 5280 Section 4.1.1.2].
///
/// ```text
/// AlgorithmIdentifier  ::=  SEQUENCE  {
///      algorithm               OBJECT IDENTIFIER,
///      parameters              ANY DEFINED BY algorithm OPTIONAL  }
/// ```
///
/// [RFC 5280 Section 4.1.1.2]: https://tools.ietf.org/html/rfc5280#section-4.1.1.2
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct AlgorithmIdentifier<Params> {
    /// Algorithm OID, i.e. the `algorithm` field in the `AlgorithmIdentifier`
    /// ASN.1 schema.
    pub oid: ObjectIdentifier,

    /// Algorithm `parameters`.
    pub parameters: Option<Params>,
}

impl<'a, Params> DecodeValue<'a> for AlgorithmIdentifier<Params>
where
    Params: Choice<'a, Error = der::Error>,
{
    type Error = der::Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, _header: Header) -> der::Result<Self> { unreachable!() 




}
}

impl<Params> EncodeValue for AlgorithmIdentifier<Params>
where
    Params: Encode,
{
    fn value_len(&self) -> der::Result<Length> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> der::Result<()> { unreachable!() 



}
}

impl<'a, Params> Sequence<'a> for AlgorithmIdentifier<Params> where
    Params: Choice<'a, Error = der::Error> + Encode
{
}

impl<'a, Params> TryFrom<&'a [u8]> for AlgorithmIdentifier<Params>
where
    Params: Choice<'a, Error = der::Error> + Encode,
{
    type Error = Error;

    fn try_from(bytes: &'a [u8]) -> Result<Self> { unreachable!() 

}
}

impl<Params> ValueOrd for AlgorithmIdentifier<Params>
where
    Params: DerOrd,
{
    fn value_cmp(&self, other: &Self) -> der::Result<Ordering> { unreachable!() 




}
}

/// `AlgorithmIdentifier` reference which has `AnyRef` parameters.
pub type AlgorithmIdentifierRef<'a> = AlgorithmIdentifier<AnyRef<'a>>;

/// `AlgorithmIdentifier` with `ObjectIdentifier` parameters.
pub type AlgorithmIdentifierWithOid = AlgorithmIdentifier<ObjectIdentifier>;

/// `AlgorithmIdentifier` reference which has `Any` parameters.
#[cfg(feature = "alloc")]
pub type AlgorithmIdentifierOwned = AlgorithmIdentifier<Any>;

impl<Params> AlgorithmIdentifier<Params> {
    /// Assert the `algorithm` OID is an expected value.
    ///
    /// # Errors
    /// Returns [`Error::OidUnknown`] if `self` does not match `expected_oid`.
    pub fn assert_algorithm_oid(&self, expected_oid: ObjectIdentifier) -> Result<ObjectIdentifier> { unreachable!() 





}
}

impl<'a> AlgorithmIdentifierRef<'a> {
    /// Assert `parameters` is an OID and has the expected value.
    ///
    /// # Errors
    /// Returns [`Error::OidUnknown`] if `self.parameters_oid()` doesn't match `expected_oid`.
    pub fn assert_parameters_oid(
        &self,
        expected_oid: ObjectIdentifier,
    ) -> Result<ObjectIdentifier> { unreachable!() 







}

    /// Assert the values of the `algorithm` and `parameters` OIDs.
    ///
    /// # Errors
    /// Returns [`Error::OidUnknown`] if `algorithm` and/or `parameters` aren't the expected values.
    pub fn assert_oids(
        &self,
        algorithm: ObjectIdentifier,
        parameters: ObjectIdentifier,
    ) -> Result<()> { unreachable!() 



}

    /// Get the `parameters` field as an [`AnyRef`].
    ///
    /// # Errors
    /// Returns [`Error::AlgorithmParametersMissing`] error if `self.parameters` are `None`.
    pub fn parameters_any(&self) -> Result<AnyRef<'a>> { unreachable!() 

}

    /// Get the `parameters` field as an [`ObjectIdentifier`].
    ///
    /// # Errors
    /// - Returns [`Error::AlgorithmParametersMissing`] error if `self.parameters` are `None`.
    /// - Returns [`Error::Asn1`] if `self.parameters` is not an OID.
    pub fn parameters_oid(&self) -> Result<ObjectIdentifier> { unreachable!() 

}

    /// Convert to a pair of [`ObjectIdentifier`]s.
    ///
    /// This method is helpful for decomposing in match statements. Note in
    /// particular that `NULL` parameters are treated the same as missing
    /// parameters.
    ///
    /// # Errors
    /// Returns an error if parameters are present but not an OID.
    pub fn oids(&self) -> der::Result<(ObjectIdentifier, Option<ObjectIdentifier>)> { unreachable!() 













}
}

/// Borrow the owned or ref `AlgorithmIdentifier` as [`AlgorithmIdentifierRef`].
pub trait AsAlgorithmIdentifierRef {
    /// Borrow the owned or ref `AlgorithmIdentifier` as [`AlgorithmIdentifierRef`].
    fn as_algo_ref<'a>(&'a self) -> AlgorithmIdentifierRef<'a>;
}

impl<'a> AsAlgorithmIdentifierRef for AlgorithmIdentifierRef<'a> {
    fn as_algo_ref(&self) -> AlgorithmIdentifierRef<'a> { unreachable!() 

}
}

#[cfg(feature = "alloc")]
mod allocating {
    use super::*;
    use der::referenced::*;

    impl<'a> RefToOwned<'a> for AlgorithmIdentifierRef<'a> {
        type Owned = AlgorithmIdentifierOwned;
        fn ref_to_owned(&self) -> Self::Owned { unreachable!() 




}
    }

    impl OwnedToRef for AlgorithmIdentifierOwned {
        type Borrowed<'a> = AlgorithmIdentifierRef<'a>;
        fn owned_to_ref(&self) -> Self::Borrowed<'_> { unreachable!() 




}
    }

    impl AsAlgorithmIdentifierRef for AlgorithmIdentifierOwned {
        fn as_algo_ref<'a>(&'a self) -> AlgorithmIdentifierRef<'a> { unreachable!() 




}
    }

    impl<'a> From<AlgorithmIdentifierRef<'a>> for AlgorithmIdentifierOwned {
        fn from(value: AlgorithmIdentifierRef) -> Self { unreachable!() 




}
    }

    impl<'a> From<&'a AlgorithmIdentifierOwned> for AlgorithmIdentifierRef<'a> {
        fn from(value: &'a AlgorithmIdentifierOwned) -> Self { unreachable!() 




}
    }
}
