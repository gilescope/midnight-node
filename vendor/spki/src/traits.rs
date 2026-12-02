//! Traits for encoding/decoding SPKI public keys.

use crate::{AlgorithmIdentifier, Error, Result, SubjectPublicKeyInfoRef};
use der::{EncodeValue, Tagged};

#[cfg(feature = "alloc")]
use {
    crate::AlgorithmIdentifierOwned,
    der::{Any, Document, asn1::BitString},
};

#[cfg(feature = "pem")]
use {
    alloc::string::String,
    der::pem::{LineEnding, PemLabel},
};

#[cfg(feature = "std")]
use std::path::Path;

#[cfg(doc)]
use crate::SubjectPublicKeyInfo;

/// Parse a public key object from an encoded SPKI document.
pub trait DecodePublicKey: Sized {
    /// Deserialize object from ASN.1 DER-encoded [`SubjectPublicKeyInfo`]
    /// (binary format).
    ///
    /// # Errors
    /// Returns decoding errors specific to the concrete type which impls this trait.
    fn from_public_key_der(bytes: &[u8]) -> Result<Self>;

    /// Deserialize PEM-encoded [`SubjectPublicKeyInfo`].
    ///
    /// Keys in this format begin with the following delimiter:
    ///
    /// ```text
    /// -----BEGIN PUBLIC KEY-----
    /// ```
    ///
    /// # Errors
    /// Returns decoding errors specific to the concrete type which impls this trait.
    #[cfg(feature = "pem")]
    fn from_public_key_pem(s: &str) -> Result<Self> { unreachable!() 



}

    /// Load public key object from an ASN.1 DER-encoded file on the local
    /// filesystem (binary format).
    ///
    /// # Errors
    /// Returns decoding errors specific to the concrete type which impls this trait.
    #[cfg(feature = "std")]
    fn read_public_key_der_file(path: impl AsRef<Path>) -> Result<Self> { unreachable!() 


}

    /// Load public key object from a PEM-encoded file on the local filesystem.
    ///
    /// # Errors
    /// Returns decoding errors specific to the concrete type which impls this trait.
    #[cfg(all(feature = "pem", feature = "std"))]
    fn read_public_key_pem_file(path: impl AsRef<Path>) -> Result<Self> { unreachable!() 



}
}

impl<T> DecodePublicKey for T
where
    T: for<'a> TryFrom<SubjectPublicKeyInfoRef<'a>, Error = Error>,
{
    fn from_public_key_der(bytes: &[u8]) -> Result<Self> { unreachable!() 

}
}

/// Serialize a public key object to a SPKI-encoded document.
#[cfg(feature = "alloc")]
pub trait EncodePublicKey {
    /// Serialize a [`Document`] containing a SPKI-encoded public key.
    ///
    /// # Errors
    /// Returns encoding errors specific to the concrete type which impls this trait.
    fn to_public_key_der(&self) -> Result<Document>;

    /// Serialize this public key as PEM-encoded SPKI with the given [`LineEnding`].
    ///
    /// # Errors
    /// Returns encoding errors specific to the concrete type which impls this trait.
    #[cfg(feature = "pem")]
    fn to_public_key_pem(&self, line_ending: LineEnding) -> Result<String> { unreachable!() 


}

    /// Write ASN.1 DER-encoded public key to the given path.
    ///
    /// # Errors
    /// Returns encoding errors specific to the concrete type which impls this trait.
    #[cfg(feature = "std")]
    fn write_public_key_der_file(&self, path: impl AsRef<Path>) -> Result<()> { unreachable!() 

}

    /// Write ASN.1 PEM-encoded public key to the given path.
    ///
    /// # Errors
    /// Returns encoding errors specific to the concrete type which impls this trait.
    #[cfg(all(feature = "pem", feature = "std"))]
    fn write_public_key_pem_file(
        &self,
        path: impl AsRef<Path>,
        line_ending: LineEnding,
    ) -> Result<()> { unreachable!() 


}
}

/// Returns `AlgorithmIdentifier` associated with the structure.
///
/// This is useful for e.g. keys for digital signature algorithms.
pub trait AssociatedAlgorithmIdentifier {
    /// Algorithm parameters.
    type Params: Tagged + EncodeValue;

    /// `AlgorithmIdentifier` for this structure.
    const ALGORITHM_IDENTIFIER: AlgorithmIdentifier<Self::Params>;
}

/// Returns `AlgorithmIdentifier` associated with the structure.
///
/// This is useful for e.g. keys for digital signature algorithms.
#[cfg(feature = "alloc")]
pub trait DynAssociatedAlgorithmIdentifier {
    /// `AlgorithmIdentifier` for this structure.
    ///
    /// # Errors
    /// Returns errors specific to the concrete type which impls this trait.
    fn algorithm_identifier(&self) -> Result<AlgorithmIdentifierOwned>;
}

#[cfg(feature = "alloc")]
impl<T> DynAssociatedAlgorithmIdentifier for T
where
    T: AssociatedAlgorithmIdentifier,
{
    fn algorithm_identifier(&self) -> Result<AlgorithmIdentifierOwned> { unreachable!() 








}
}

/// Returns [`AlgorithmIdentifier`] associated with the signature system.
///
/// Unlike [`AssociatedAlgorithmIdentifier`] this is intended to be implemented for public and/or
/// private keys.
pub trait SignatureAlgorithmIdentifier {
    /// Algorithm parameters.
    type Params: Tagged + EncodeValue;

    /// `AlgorithmIdentifier` for the corresponding signature system.
    const SIGNATURE_ALGORITHM_IDENTIFIER: AlgorithmIdentifier<Self::Params>;
}

/// Returns [`AlgorithmIdentifierOwned`] associated with the signature system.
///
/// Unlike [`AssociatedAlgorithmIdentifier`] this is intended to be implemented for public and/or
/// private keys.
#[cfg(feature = "alloc")]
pub trait DynSignatureAlgorithmIdentifier {
    /// `AlgorithmIdentifier` for the corresponding signature system.
    ///
    /// # Errors
    /// Returns errors specific to the concrete type which impls this trait.
    fn signature_algorithm_identifier(&self) -> Result<AlgorithmIdentifierOwned>;
}

#[cfg(feature = "alloc")]
impl<T> DynSignatureAlgorithmIdentifier for T
where
    T: SignatureAlgorithmIdentifier,
{
    fn signature_algorithm_identifier(&self) -> Result<AlgorithmIdentifierOwned> { unreachable!() 








}
}

/// Returns the [`BitString`] encoding of the signature.
///
/// X.509 and CSR structures require signatures to be `BitString` encoded.
#[cfg(feature = "alloc")]
pub trait SignatureBitStringEncoding {
    /// `BitString` encoding for this signature.
    ///
    /// # Errors
    /// Returns errors specific to the concrete type which impls this trait.
    fn to_bitstring(&self) -> der::Result<BitString>;
}
