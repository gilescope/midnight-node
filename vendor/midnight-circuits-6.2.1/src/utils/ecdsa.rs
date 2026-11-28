// This file is part of MIDNIGHT-ZK.
// Copyright (C) 2025 Midnight Foundation
// SPDX-License-Identifier: Apache-2.0
// Licensed under the Apache License, Version 2.0 (the "License");
// You may not use this file except in compliance with the License.
// You may obtain a copy of the License at
// http://www.apache.org/licenses/LICENSE-2.0
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Helper module for cpu ECDSA signatures over SECP256k1
use base64::DecodeError;
use ff::Field;
use group::{Curve, GroupEncoding, UncompressedEncoding};
use midnight_curves::secp256k1::{
    Fp as secp256k1Base, Fq as secp256k1Scalar, Secp256k1, Secp256k1Affine,
};
use rand::RngCore;

#[derive(Clone, Debug)]
/// ECDSA implemented over SECP256k1
pub struct Ecdsa;

/// ECDSA public key
pub type PublicKey = Secp256k1;

/// ECDSA secret key
pub type SecretKey = secp256k1Scalar;

#[derive(Clone, Copy, Debug)]

/// ECDSA signature
pub struct ECDSASig {
    // LE encoded r.
    r: [u8; 32],
    s: secp256k1Scalar,
}

impl ECDSASig {
    /// Return `r` scalar as bytes
    pub fn get_r(&self) -> [u8; 32] { unreachable!() 

}

    /// Return `s` scalar
    pub fn get_s(&self) -> secp256k1Scalar { unreachable!() 

}

    /// Create ECDSASig from a slice where:
    ///  - First 32 bytes represent LE-encoded r.
    ///  - Next 32 bytes represent LE-encoded s.
    pub fn from_bytes_le(bytes: &[u8]) -> Self { unreachable!() 






}

    /// Create ECDSASig from a slice where:
    ///  - First 32 bytes represent BE-encoded r.
    ///  - Next 32 bytes represent BE-encoded s.
    pub fn from_bytes_be(bytes: &[u8]) -> Self { unreachable!() 












}
}

impl Ecdsa {
    /// Generate keypair
    pub fn keygen<R: RngCore>(rng: &mut R) -> (PublicKey, SecretKey) { unreachable!() 



}

    /// Produce a signature for `msg_hash`
    pub fn sign<R: RngCore>(sk: &SecretKey, msg_hash: &secp256k1Scalar, rng: &mut R) -> ECDSASig { unreachable!() 









}

    /// Verify a `signature` for `msg_hash` over key `pk`
    pub fn verify(pk: &PublicKey, msg_hash: &secp256k1Scalar, signature: &ECDSASig) -> bool { unreachable!() 








}
}

// Note: Does this trait makes sense? If so, should it be moved somewhere else?
/// This represents an object that can be obtained from a base64 encoding.
pub trait FromBase64: Sized {
    /// Returns an element from its base64 encoding.
    fn from_base64(base64_bytes: &[u8]) -> Result<Self, DecodeError>;
}

impl FromBase64 for ECDSASig {
    /// Create ECDSASig from a JWT Base64 encoded blob of bytes.
    fn from_base64(base64_bytes: &[u8]) -> Result<Self, DecodeError> { unreachable!() 


}
}

impl FromBase64 for PublicKey {
    /// Input must be base64 encoding of the compressed point in BE.
    fn from_base64(base64_bytes: &[u8]) -> Result<Self, DecodeError> { unreachable!() 
























}
}

/// Receives a public key in JWK format: (x, y) coordinates base64 encoded.
/// Returns the public key as a curve point.
fn from_jwk(x: &[u8], y: &[u8]) -> Result<PublicKey, DecodeError> { unreachable!() 











}
