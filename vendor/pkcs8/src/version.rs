//! PKCS#8 version identifier.

use crate::Error;
use der::{Decode, Encode, FixedTag, Reader, Tag, Tagged, Writer};

/// Version identifier for PKCS#8 documents.
///
/// (RFC 5958 designates `0` and `1` as the only valid versions for PKCS#8 documents)
#[derive(Clone, Debug, Copy, PartialEq, Eq)]
pub enum Version {
    /// Denotes PKCS#8 v1: no public key field.
    V1 = 0,

    /// Denotes PKCS#8 v2: `OneAsymmetricKey` with public key field.
    V2 = 1,
}

impl Version {
    /// Is this version expected to have a public key?
    #[must_use]
    pub fn has_public_key(self) -> bool { unreachable!() 




}
}

impl<'a> Decode<'a> for Version {
    type Error = der::Error;

    fn decode<R: Reader<'a>>(reader: &mut R) -> der::Result<Self> { unreachable!() 

}
}

impl Encode for Version {
    fn encoded_len(&self) -> der::Result<der::Length> { unreachable!() 

}

    fn encode(&self, writer: &mut impl Writer) -> der::Result<()> { unreachable!() 

}
}

impl From<Version> for u8 {
    fn from(version: Version) -> Self { unreachable!() 

}
}

impl TryFrom<u8> for Version {
    type Error = Error;
    fn try_from(byte: u8) -> Result<Version, Error> { unreachable!() 





}
}

impl FixedTag for Version {
    const TAG: Tag = Tag::Integer;
}
