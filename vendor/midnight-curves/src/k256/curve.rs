// This file is part of MIDNIGHT-ZK.
// Copyright (C) Midnight Foundation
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

//! Secp256k1 curve types using k256.

use ff::Field as FfField;
use group::{Curve, Group, GroupEncoding};
use k256::{
    elliptic_curve::{
        ff::PrimeField as K256PrimeField,
        group::GroupEncoding as K256GroupEncoding,
        point::AffineCoordinates,
        sec1::{FromEncodedPoint, ToEncodedPoint},
        BatchNormalize, Group as K256Group,
    },
    AffinePoint, ProjectivePoint,
};
use subtle::{Choice, CtOption};

use super::{Fp, Fq};

/// secp256k1 curve point in projective coordinates.
// NOTE: Necessary to implement group::Curve, which is necessary to implement
// CircuitCurve. This wrapper may be removed when CircuitCurve no longer needs
// group::Curve.
#[derive(Clone, Copy, Debug, Default)]
pub struct K256(pub ProjectivePoint);

/// secp256k1 curve point in affine coordinates.
#[derive(Clone, Copy, Debug)]
pub struct K256Affine(pub AffinePoint);

impl K256 {
    /// Returns the identity point.
    pub fn identity() -> Self { unreachable!() 

}

    /// Returns the designated generator.
    pub fn generator() -> Self { unreachable!() 

}

    /// Returns the cubic root of unity in the base field for GLV endomorphism.
    /// ZETA^3 = 1 mod p, ZETA != 1.
    pub fn base_zeta() -> Fp { unreachable!() 







}

    /// Returns the cubic root of unity in the scalar field for GLV
    /// endomorphism. ZETA^3 = 1 mod n, ZETA != 1.
    pub fn scalar_zeta() -> Fq { unreachable!() 








}
}

impl K256Affine {
    /// Returns the identity point.
    pub fn identity() -> Self { unreachable!() 

}

    /// Returns the generator point.
    pub fn generator() -> Self { unreachable!() 

}

    /// Returns the x coordinate.
    pub fn x(&self) -> Fp { unreachable!() 

}

    /// Returns the y coordinate.
    pub fn y(&self) -> Fp { unreachable!() 




}

    /// Creates an affine point from x and y coordinates.
    pub fn from_xy(x: Fp, y: Fp) -> Option<Self> { unreachable!() 










}
}

impl Default for K256Affine {
    fn default() -> Self { unreachable!() 

}
}

// ============================================================================
// Group and Curve trait implementations
// ============================================================================

impl Group for K256 {
    type Scalar = Fq;

    fn random(mut rng: impl rand_core::RngCore) -> Self { unreachable!() 



}

    fn identity() -> Self { unreachable!() 

}

    fn generator() -> Self { unreachable!() 

}

    fn is_identity(&self) -> Choice { unreachable!() 

}

    fn double(&self) -> Self { unreachable!() 

}
}

impl Curve for K256 {
    type AffineRepr = K256Affine;

    fn to_affine(&self) -> Self::AffineRepr { unreachable!() 

}

    fn batch_normalize(p: &[Self], q: &mut [Self::AffineRepr]) { unreachable!() 









}
}

// ============================================================================
// CompressedPoint wrapper and GroupEncoding
// ============================================================================

// GroupEncoding requires Repr: Default which [u8; 33] doesn't implement.
// We use a wrapper type instead.
#[derive(Clone, Copy, Debug)]
pub struct CompressedPoint([u8; 33]);

impl Default for CompressedPoint {
    fn default() -> Self { unreachable!() 

}
}

impl AsRef<[u8]> for CompressedPoint {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl AsMut<[u8]> for CompressedPoint {
    fn as_mut(&mut self) -> &mut [u8] { unreachable!() 

}
}

impl From<[u8; 33]> for CompressedPoint {
    fn from(bytes: [u8; 33]) -> Self { unreachable!() 

}
}

impl From<CompressedPoint> for [u8; 33] {
    fn from(cp: CompressedPoint) -> Self { unreachable!() 

}
}

impl GroupEncoding for K256 {
    type Repr = CompressedPoint;

    fn from_bytes(bytes: &Self::Repr) -> CtOption<Self> { unreachable!() 


}

    fn from_bytes_unchecked(bytes: &Self::Repr) -> CtOption<Self> { unreachable!() 

}

    fn to_bytes(&self) -> Self::Repr { unreachable!() 


}
}

impl GroupEncoding for K256Affine {
    type Repr = CompressedPoint;

    fn from_bytes(bytes: &Self::Repr) -> CtOption<Self> { unreachable!() 


}

    fn from_bytes_unchecked(bytes: &Self::Repr) -> CtOption<Self> { unreachable!() 

}

    fn to_bytes(&self) -> Self::Repr { unreachable!() 


}
}

// ============================================================================
// Pure wrapper trait implementations (delegate to inner type)
// ============================================================================

use core::{
    iter::Sum,
    ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use subtle::{ConditionallySelectable, ConstantTimeEq};

impl PartialEq for K256 {
    fn eq(&self, other: &Self) -> bool { unreachable!() 

}
}

impl Eq for K256 {}

impl PartialEq for K256Affine {
    fn eq(&self, other: &Self) -> bool { unreachable!() 

}
}

impl Eq for K256Affine {}

impl ConstantTimeEq for K256 {
    fn ct_eq(&self, other: &Self) -> Choice { unreachable!() 

}
}

impl ConstantTimeEq for K256Affine {
    fn ct_eq(&self, other: &Self) -> Choice { unreachable!() 

}
}

impl ConditionallySelectable for K256 {
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self { unreachable!() 

}
}

impl ConditionallySelectable for K256Affine {
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self { unreachable!() 

}
}

// Arithmetic operations for K256.
impl Add for K256 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { unreachable!() 

}
}

impl Add<&K256> for K256 {
    type Output = Self;
    fn add(self, rhs: &K256) -> Self { unreachable!() 

}
}

impl Add<K256Affine> for K256 {
    type Output = Self;
    fn add(self, rhs: K256Affine) -> Self { unreachable!() 

}
}

impl Add<&K256Affine> for K256 {
    type Output = Self;
    fn add(self, rhs: &K256Affine) -> Self { unreachable!() 

}
}

impl AddAssign for K256 {
    fn add_assign(&mut self, rhs: Self) { unreachable!() 

}
}

impl AddAssign<&K256> for K256 {
    fn add_assign(&mut self, rhs: &K256) { unreachable!() 

}
}

impl AddAssign<K256Affine> for K256 {
    fn add_assign(&mut self, rhs: K256Affine) { unreachable!() 

}
}

impl AddAssign<&K256Affine> for K256 {
    fn add_assign(&mut self, rhs: &K256Affine) { unreachable!() 

}
}

impl Sub for K256 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self { unreachable!() 

}
}

impl Sub<&K256> for K256 {
    type Output = Self;
    fn sub(self, rhs: &K256) -> Self { unreachable!() 

}
}

impl Sub<K256Affine> for K256 {
    type Output = Self;
    fn sub(self, rhs: K256Affine) -> Self { unreachable!() 

}
}

impl Sub<&K256Affine> for K256 {
    type Output = Self;
    fn sub(self, rhs: &K256Affine) -> Self { unreachable!() 

}
}

impl SubAssign for K256 {
    fn sub_assign(&mut self, rhs: Self) { unreachable!() 

}
}

impl SubAssign<&K256> for K256 {
    fn sub_assign(&mut self, rhs: &K256) { unreachable!() 

}
}

impl SubAssign<K256Affine> for K256 {
    fn sub_assign(&mut self, rhs: K256Affine) { unreachable!() 

}
}

impl SubAssign<&K256Affine> for K256 {
    fn sub_assign(&mut self, rhs: &K256Affine) { unreachable!() 

}
}

impl Neg for K256 {
    type Output = Self;
    fn neg(self) -> Self { unreachable!() 

}
}

impl Neg for &K256 {
    type Output = K256;
    fn neg(self) -> K256 { unreachable!() 

}
}

// Scalar multiplication.
impl Mul<Fq> for K256 {
    type Output = Self;
    fn mul(self, rhs: Fq) -> Self { unreachable!() 

}
}

impl Mul<&Fq> for K256 {
    type Output = Self;
    fn mul(self, rhs: &Fq) -> Self { unreachable!() 

}
}

impl Mul<K256> for Fq {
    type Output = K256;
    fn mul(self, rhs: K256) -> K256 { unreachable!() 

}
}

impl Mul<&K256> for Fq {
    type Output = K256;
    fn mul(self, rhs: &K256) -> K256 { unreachable!() 

}
}

impl MulAssign<Fq> for K256 {
    fn mul_assign(&mut self, rhs: Fq) { unreachable!() 

}
}

impl MulAssign<&Fq> for K256 {
    fn mul_assign(&mut self, rhs: &Fq) { unreachable!() 

}
}

// Sum trait.
impl Sum for K256 {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self { unreachable!() 

}
}

impl<'a> Sum<&'a K256> for K256 {
    fn sum<I: Iterator<Item = &'a K256>>(iter: I) -> Self { unreachable!() 

}
}

// Conversions between K256 and K256Affine.
impl From<K256Affine> for K256 {
    fn from(affine: K256Affine) -> Self { unreachable!() 

}
}

impl From<&K256Affine> for K256 {
    fn from(affine: &K256Affine) -> Self { unreachable!() 

}
}

impl From<K256> for K256Affine {
    fn from(proj: K256) -> Self { unreachable!() 

}
}

impl From<&K256> for K256Affine {
    fn from(proj: &K256) -> Self { unreachable!() 

}
}

#[cfg(test)]
mod tests {
    use group::{Curve, Group};
    use rand_core::SeedableRng;
    use rand_xorshift::XorShiftRng;

    use super::*;

    const TEST_ITERATIONS: usize = 100;

    fn seeded_rng() -> XorShiftRng {
        XorShiftRng::from_seed([
            0x59, 0x62, 0xbe, 0x5d, 0x76, 0x3d, 0x31, 0x8d, 0x17, 0xdb, 0x37, 0x32, 0x54, 0x06,
            0xbc, 0xe5,
        ])
    }

    #[test]
    fn test_affine_coordinates() {
        let mut rng = seeded_rng();

        for _ in 0..TEST_ITERATIONS {
            let point = K256::random(&mut rng);
            let affine = point.to_affine();
            let x = affine.x();
            let y = affine.y();

            // Reconstruct point from coordinates.
            let reconstructed = K256Affine::from_xy(x, y);
            assert_eq!(reconstructed.expect("Valid affine point"), affine);
        }
    }

    #[test]
    fn test_batch_normalize() {
        let mut rng = seeded_rng();

        for _ in 0..50 {
            let points: Vec<K256> = (0..10).map(|_| K256::random(&mut rng)).collect();
            let mut affine_points = vec![K256Affine::identity(); points.len()];

            K256::batch_normalize(&points, &mut affine_points);

            for (proj, affine) in points.iter().zip(affine_points.iter()) {
                assert_eq!(proj.to_affine(), *affine);
            }
        }
    }

    #[test]
    fn test_base_zeta_cubed_is_one() {
        let zeta = K256::base_zeta();
        let zeta_squared = zeta * zeta;
        let zeta_cubed = zeta_squared * zeta;

        assert_eq!(zeta_cubed, Fp::ONE);
        assert_ne!(zeta_squared, Fp::ONE);
    }

    #[test]
    fn test_scalar_zeta_cubed_is_one() {
        let zeta = K256::scalar_zeta();
        let zeta_squared = zeta * zeta;
        let zeta_cubed = zeta_squared * zeta;

        assert_eq!(zeta_cubed, Fq::ONE);
        assert_ne!(zeta_squared, Fq::ONE);
    }
}
