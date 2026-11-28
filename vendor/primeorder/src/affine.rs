//! Affine curve points.

#![allow(clippy::op_ref)]

use crate::{PrimeCurveParams, ProjectivePoint};
use core::borrow::Borrow;
use elliptic_curve::{
    Error, FieldBytes, Generate, PublicKey, Result, Scalar,
    bigint::modular::Retrieve,
    ctutils::{self, CtGt as _, CtSelect as _},
    ff::{Field, PrimeField},
    group::{CurveAffine, GroupEncoding},
    ops::{Double, Mul, MulVartime, Neg},
    point::{AffineCoordinates, DecompactPoint, DecompressPoint, NonIdentity},
    rand_core::{TryCryptoRng, TryRng},
    sec1::{self, CompressedPoint, FromSec1Point, Sec1Point, ToCompactSec1Point, ToSec1Point},
    subtle::{Choice, ConditionallySelectable, ConstantTimeEq, CtOption},
    zeroize::DefaultIsZeroes,
};

#[cfg(feature = "serde")]
use serdect::serde::{Deserialize, Serialize, de, ser};

/// Point on a Weierstrass curve in affine coordinates.
#[derive(Clone, Copy, Debug)]
pub struct AffinePoint<C: PrimeCurveParams> {
    /// x-coordinate
    pub(crate) x: C::FieldElement,

    /// y-coordinate
    pub(crate) y: C::FieldElement,

    /// Is this point the point at infinity? 0 = no, 1 = yes
    ///
    /// This is a proxy for [`Choice`], but uses `u8` instead to permit `const`
    /// constructors for `IDENTITY` and `GENERATOR`.
    pub(crate) infinity: u8,
}

impl<C> AffinePoint<C>
where
    C: PrimeCurveParams,
{
    /// Additive identity of the group a.k.a. the point at infinity.
    pub const IDENTITY: Self = Self {
        x: C::FieldElement::ZERO,
        y: C::FieldElement::ZERO,
        infinity: 1,
    };

    /// Base point of the curve.
    pub const GENERATOR: Self = Self {
        x: C::GENERATOR.0,
        y: C::GENERATOR.1,
        infinity: 0,
    };

    /// Is this point the point at infinity?
    pub fn is_identity(&self) -> Choice { unreachable!() 

}

    /// Conditionally negate [`AffinePoint`] for use with point compaction.
    fn to_compact(self) -> Self { unreachable!() 








}

    /// Internal RNG that avoids a `TryCryptoRng` bound so we can use it with `group`.
    ///
    /// TODO(tarcieri): find some way to avoid this?
    pub(crate) fn try_random<R: TryRng + ?Sized>(
        rng: &mut R,
    ) -> core::result::Result<Self, R::Error> { unreachable!() 










}
}

impl<C> AffineCoordinates for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    type FieldRepr = FieldBytes<C>;

    fn from_coordinates(x: &Self::FieldRepr, y: &Self::FieldRepr) -> CtOption<Self> { unreachable!() 







}

    fn x(&self) -> FieldBytes<C> { unreachable!() 

}

    fn y(&self) -> FieldBytes<C> { unreachable!() 

}

    fn x_is_odd(&self) -> Choice { unreachable!() 

}

    fn y_is_odd(&self) -> Choice { unreachable!() 

}
}

impl<C> ConditionallySelectable for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    #[inline(always)]
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self {
        Self {
            x: C::FieldElement::conditional_select(&a.x, &b.x, choice),
            y: C::FieldElement::conditional_select(&a.y, &b.y, choice),
            infinity: u8::conditional_select(&a.infinity, &b.infinity, choice),
        }
    }
}

impl<C> ConstantTimeEq for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn ct_eq(&self, other: &Self) -> Choice { unreachable!() 

}
}

impl<C> ctutils::CtEq for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn ct_eq(&self, other: &Self) -> ctutils::Choice { unreachable!() 

}
}

impl<C> ctutils::CtSelect for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn ct_select(&self, other: &Self, choice: ctutils::Choice) -> Self { unreachable!() 

}
}

impl<C> Default for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn default() -> Self { unreachable!() 

}
}

impl<C> DefaultIsZeroes for AffinePoint<C> where C: PrimeCurveParams {}

impl<C> DecompressPoint<C> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn decompress(x_bytes: &FieldBytes<C>, y_is_odd: Choice) -> CtOption<Self> { unreachable!() 














}
}

impl<C> DecompactPoint<C> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn decompact(x_bytes: &FieldBytes<C>) -> CtOption<Self> { unreachable!() 

}
}

impl<C> Eq for AffinePoint<C> where C: PrimeCurveParams {}

impl<C> FromSec1Point<C> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    /// Attempts to parse the given [`Sec1Point`] as an SEC1-encoded
    /// [`AffinePoint`].
    ///
    /// # Returns
    ///
    /// `None` value if `encoded_point` is not on the secp384r1 curve.
    fn from_sec1_point(encoded_point: &Sec1Point<C>) -> ctutils::CtOption<Self> { unreachable!() 








}
}

impl<C> From<NonIdentity<AffinePoint<C>>> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn from(affine: NonIdentity<AffinePoint<C>>) -> Self { unreachable!() 

}
}

impl<C> From<ProjectivePoint<C>> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn from(p: ProjectivePoint<C>) -> AffinePoint<C> { unreachable!() 

}
}

impl<C> From<&ProjectivePoint<C>> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn from(p: &ProjectivePoint<C>) -> AffinePoint<C> { unreachable!() 

}
}

impl<C> From<PublicKey<C>> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn from(public_key: PublicKey<C>) -> AffinePoint<C> { unreachable!() 

}
}

impl<C> From<&PublicKey<C>> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn from(public_key: &PublicKey<C>) -> AffinePoint<C> { unreachable!() 

}
}

impl<C> From<AffinePoint<C>> for Sec1Point<C>
where
    C: PrimeCurveParams,
{
    fn from(affine: AffinePoint<C>) -> Sec1Point<C> { unreachable!() 

}
}

impl<C> Generate for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn try_generate_from_rng<R: TryCryptoRng + ?Sized>(
        rng: &mut R,
    ) -> core::result::Result<Self, R::Error> { unreachable!() 

}
}

impl<C> GroupEncoding for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    type Repr = CompressedPoint<C>;

    /// NOTE: not constant-time with respect to identity point
    fn from_bytes(bytes: &Self::Repr) -> CtOption<Self> { unreachable!() 













}

    fn from_bytes_unchecked(bytes: &Self::Repr) -> CtOption<Self> { unreachable!() 


}

    fn to_bytes(&self) -> Self::Repr { unreachable!() 




}
}

impl<C> PartialEq for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn eq(&self, other: &Self) -> bool { unreachable!() 

}
}

impl<C> CurveAffine for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    type Curve = ProjectivePoint<C>;
    type Scalar = Scalar<C>;

    fn identity() -> AffinePoint<C> { unreachable!() 

}

    fn generator() -> AffinePoint<C> { unreachable!() 

}

    fn is_identity(&self) -> Choice { unreachable!() 

}

    fn to_curve(&self) -> ProjectivePoint<C> { unreachable!() 

}
}

impl<C> ToCompactSec1Point<C> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    /// Serialize this value as a  SEC1 compact [`Sec1Point`]
    fn to_compact_encoded_point(&self) -> ctutils::CtOption<Sec1Point<C>> { unreachable!() 










}
}

impl<C> ToSec1Point<C> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn to_sec1_point(&self, compress: bool) -> Sec1Point<C> { unreachable!() 









}
}

/// The constant-time alternative is available at [`NonIdentity::new()`].
impl<C> TryFrom<AffinePoint<C>> for NonIdentity<AffinePoint<C>>
where
    C: PrimeCurveParams,
{
    type Error = Error;

    fn try_from(affine_point: AffinePoint<C>) -> Result<Self> { unreachable!() 

}
}

impl<C> TryFrom<Sec1Point<C>> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    type Error = Error;

    fn try_from(point: Sec1Point<C>) -> Result<AffinePoint<C>> { unreachable!() 

}
}

impl<C> TryFrom<&Sec1Point<C>> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    type Error = Error;

    fn try_from(point: &Sec1Point<C>) -> Result<AffinePoint<C>> { unreachable!() 

}
}

impl<C> TryFrom<AffinePoint<C>> for PublicKey<C>
where
    C: PrimeCurveParams,
{
    type Error = Error;

    fn try_from(affine_point: AffinePoint<C>) -> Result<PublicKey<C>> { unreachable!() 

}
}

impl<C> TryFrom<&AffinePoint<C>> for PublicKey<C>
where
    C: PrimeCurveParams,
{
    type Error = Error;

    fn try_from(affine_point: &AffinePoint<C>) -> Result<PublicKey<C>> { unreachable!() 

}
}

//
// Arithmetic trait impls
//

impl<C, S> Mul<S> for AffinePoint<C>
where
    C: PrimeCurveParams,
    S: Borrow<Scalar<C>>,
    ProjectivePoint<C>: Double,
{
    type Output = ProjectivePoint<C>;

    #[inline]
    fn mul(self, scalar: S) -> ProjectivePoint<C> { unreachable!() 

}
}

impl<C, S> Mul<S> for &AffinePoint<C>
where
    C: PrimeCurveParams,
    S: Borrow<Scalar<C>>,
    ProjectivePoint<C>: Double,
{
    type Output = ProjectivePoint<C>;

    #[inline]
    fn mul(self, scalar: S) -> ProjectivePoint<C> { unreachable!() 

}
}

impl<C, S> MulVartime<S> for AffinePoint<C>
where
    C: PrimeCurveParams,
    S: Borrow<Scalar<C>>,
    ProjectivePoint<C>: Double,
{
    #[inline]
    fn mul_vartime(self, scalar: S) -> ProjectivePoint<C> { unreachable!() 

}
}

impl<C, S> MulVartime<S> for &AffinePoint<C>
where
    C: PrimeCurveParams,
    S: Borrow<Scalar<C>>,
    ProjectivePoint<C>: Double,
{
    #[inline]
    fn mul_vartime(self, scalar: S) -> ProjectivePoint<C> { unreachable!() 

}
}

impl<C> Neg for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    type Output = Self;

    #[inline]
    fn neg(self) -> Self { unreachable!() 





}
}

impl<C> Neg for &AffinePoint<C>
where
    C: PrimeCurveParams,
{
    type Output = AffinePoint<C>;

    #[inline]
    fn neg(self) -> AffinePoint<C> { unreachable!() 

}
}

//
// serde support
//

#[cfg(feature = "serde")]
impl<C> Serialize for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn serialize<S>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error>
    where
        S: ser::Serializer,
    { unreachable!() 

}
}

#[cfg(feature = "serde")]
impl<'de, C> Deserialize<'de> for AffinePoint<C>
where
    C: PrimeCurveParams,
{
    fn deserialize<D>(deserializer: D) -> core::result::Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    { unreachable!() 



}
}
