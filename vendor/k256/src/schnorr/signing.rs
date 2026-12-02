//! Taproot Schnorr signing key.

use super::{AUX_TAG, CHALLENGE_TAG, NONCE_TAG, Signature, VerifyingKey, tagged_hash};
use crate::{
    AffinePoint, FieldBytes, NonZeroScalar, ProjectivePoint, PublicKey, Scalar, SecretKey,
};
use core::fmt;
use elliptic_curve::{
    Generate,
    ops::Reduce,
    rand_core::{CryptoRng, TryCryptoRng},
    subtle::ConditionallySelectable,
    zeroize::{Zeroize, ZeroizeOnDrop},
};
use sha2::{Digest, Sha256};
use signature::{
    DigestSigner, Error, KeypairRef, MultipartSigner, RandomizedDigestSigner,
    RandomizedMultipartSigner, RandomizedSigner, Result, Signer,
    digest::{Update, consts::U32},
    hazmat::{PrehashSigner, RandomizedPrehashSigner},
};

#[cfg(feature = "serde")]
use serdect::serde::{Deserialize, Serialize, de, ser};
#[cfg(debug_assertions)]
use signature::hazmat::PrehashVerifier;

/// Number of bytes of auxiliary randomness.
const AUX_RAND_BYTES: usize = 32;

/// Taproot Schnorr signing key.
#[derive(Clone)]
pub struct SigningKey {
    /// Secret key material
    secret_key: NonZeroScalar,

    /// Verifying key
    verifying_key: VerifyingKey,
}

impl SigningKey {
    /// Parse signing key from big endian-encoded bytes.
    ///
    /// # Errors
    /// Returns [`Error`] in the event the provided bytes overflow the curve order `n`.
    pub fn from_bytes(bytes: &FieldBytes) -> Result<Self> { unreachable!() 




}

    /// Parse signing key from big endian-encoded byte slice.
    ///
    /// # Errors
    /// Returns [`Error`] if `bytes` is not 32-bytes long, or if it overflows the curve order `n`.
    pub fn from_slice(bytes: &[u8]) -> Result<Self> { unreachable!() 


}

    /// Serialize as bytes.
    #[must_use]
    pub fn to_bytes(&self) -> FieldBytes { unreachable!() 

}

    /// Get the [`VerifyingKey`] that corresponds to this signing key.
    #[must_use]
    pub fn verifying_key(&self) -> &VerifyingKey { unreachable!() 

}

    /// Borrow the secret [`NonZeroScalar`] value for this key.
    ///
    /// <div class="warning">
    /// <b>Security Warning<b>
    ///
    /// This value is key material. Please treat it with the care it deserves!
    /// </div>
    #[must_use]
    pub fn as_nonzero_scalar(&self) -> &NonZeroScalar { unreachable!() 

}

    /// Compute Schnorr signature.
    ///
    /// This is a low-level interface intended only for use cases that need to explicitly pass
    /// `aux_rand` rather than deriving it from an RNG.
    ///
    /// Prefer higher-level APIs like `Signer`, `RandomizedSigner`, or `(Randomized)PrehashSigner`
    /// instead whenever possible.
    ///
    /// # Errors
    /// Returns an error if the generated signature would be invalid (i.e. if derived `k` were `0`).
    #[doc(hidden)]
    pub fn sign_raw(&self, msg: &[u8], aux_rand: &[u8; AUX_RAND_BYTES]) -> Result<Signature> { unreachable!() 







































}

    /// Deprecated: Generate a cryptographically random [`SigningKey`].
    #[deprecated(since = "0.14.0", note = "use the `Generate` trait instead")]
    pub fn random<R: CryptoRng + ?Sized>(rng: &mut R) -> Self { unreachable!() 

}
}

impl From<NonZeroScalar> for SigningKey {
    #[inline]
    fn from(mut secret_key: NonZeroScalar) -> SigningKey { unreachable!() 


















}
}

impl From<SecretKey> for SigningKey {
    #[inline]
    fn from(secret_key: SecretKey) -> SigningKey { unreachable!() 

}
}

impl From<&SecretKey> for SigningKey {
    fn from(secret_key: &SecretKey) -> SigningKey { unreachable!() 

}
}

impl Generate for SigningKey {
    fn try_generate_from_rng<R: TryCryptoRng + ?Sized>(
        rng: &mut R,
    ) -> core::result::Result<Self, R::Error> { unreachable!() 

}
}

impl TryFrom<&[u8]> for SigningKey {
    type Error = Error;

    fn try_from(bytes: &[u8]) -> Result<SigningKey> { unreachable!() 

}
}

impl fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 



}
}

//
// `*Signer` trait impls
//

impl<D> DigestSigner<D, Signature> for SigningKey
where
    D: Digest<OutputSize = U32> + Update,
{
    fn try_sign_digest<F: Fn(&mut D) -> Result<()>>(&self, f: F) -> Result<Signature> { unreachable!() 



}
}

impl PrehashSigner<Signature> for SigningKey {
    fn sign_prehash(&self, prehash: &[u8]) -> Result<Signature> { unreachable!() 












}
}

impl<D> RandomizedDigestSigner<D, Signature> for SigningKey
where
    D: Digest<OutputSize = U32> + Update,
{
    fn try_sign_digest_with_rng<R: TryCryptoRng + ?Sized, F: Fn(&mut D) -> Result<()>>(
        &self,
        rng: &mut R,
        f: F,
    ) -> Result<Signature> { unreachable!() 







}
}

impl RandomizedSigner<Signature> for SigningKey {
    fn try_sign_with_rng<R: TryCryptoRng + ?Sized>(
        &self,
        rng: &mut R,
        msg: &[u8],
    ) -> Result<Signature> { unreachable!() 

}
}

impl RandomizedMultipartSigner<Signature> for SigningKey {
    fn try_multipart_sign_with_rng<R: TryCryptoRng + ?Sized>(
        &self,
        rng: &mut R,
        msg: &[&[u8]],
    ) -> Result<Signature> { unreachable!() 




}
}

impl RandomizedPrehashSigner<Signature> for SigningKey {
    fn sign_prehash_with_rng<R: TryCryptoRng + ?Sized>(
        &self,
        rng: &mut R,
        prehash: &[u8],
    ) -> Result<Signature> { unreachable!() 





}
}

impl Signer<Signature> for SigningKey {
    fn try_sign(&self, msg: &[u8]) -> Result<Signature> { unreachable!() 

}
}

impl MultipartSigner<Signature> for SigningKey {
    fn try_multipart_sign(&self, msg: &[&[u8]]) -> Result<Signature> { unreachable!() 




}
}

//
// Other trait impls
//

impl AsRef<VerifyingKey> for SigningKey {
    fn as_ref(&self) -> &VerifyingKey { unreachable!() 

}
}

impl Drop for SigningKey {
    fn drop(&mut self) { unreachable!() 

}
}

impl KeypairRef for SigningKey {
    type VerifyingKey = VerifyingKey;
}

impl ZeroizeOnDrop for SigningKey {}

#[cfg(feature = "serde")]
impl Serialize for SigningKey {
    fn serialize<S>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error>
    where
        S: ser::Serializer,
    { unreachable!() 

}
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for SigningKey {
    fn deserialize<D>(deserializer: D) -> core::result::Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    { unreachable!() 

}
}
