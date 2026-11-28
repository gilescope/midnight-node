use core::{
    borrow::Borrow,
    fmt,
    iter::Sum,
    ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use blst::*;
use ff::Field;
use group::Group;
use rand_core::RngCore;
use subtle::{Choice, ConstantTimeEq};

use super::{fp::Fp, fp12::Fp12, fp2::Fp2, fp6::Fp6, Fq};

/// This is an element of $\mathbb{G}_T$, the target group of the pairing
/// function. As with $\mathbb{G}_1$ and $\mathbb{G}_2$ this group has order
/// $q$.
///
/// Typically, $\mathbb{G}_T$ is written multiplicatively but we will write it
/// additively to keep code and abstractions consistent.
#[derive(Copy, Clone, Debug, Default)]
#[repr(transparent)]
pub struct Gt(pub(crate) Fp12);

impl fmt::Display for Gt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl core::hash::Hash for Gt {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) { unreachable!() 

}
}

impl From<Fp12> for Gt {
    fn from(fp12: Fp12) -> Self { unreachable!() 

}
}

impl From<Gt> for Fp12 {
    fn from(gt: Gt) -> Self { unreachable!() 

}
}

impl Eq for Gt {}

impl PartialEq for Gt {
    #[inline]
    fn eq(&self, other: &Self) -> bool { unreachable!() 

}
}

impl Neg for &Gt {
    type Output = Gt;

    #[inline]
    fn neg(self) -> Gt { unreachable!() 




}
}

impl Neg for Gt {
    type Output = Gt;

    #[inline]
    fn neg(self) -> Gt { unreachable!() 

}
}

impl Add<&Gt> for &Gt {
    type Output = Gt;

    #[inline]
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn add(self, rhs: &Gt) -> Gt { unreachable!() 

}
}

impl Sub<&Gt> for &Gt {
    type Output = Gt;

    #[inline]
    fn sub(self, rhs: &Gt) -> Gt { unreachable!() 

}
}

impl Mul<&Fq> for &Gt {
    type Output = Gt;

    #[allow(clippy::suspicious_arithmetic_impl)]
    fn mul(self, scalar: &Fq) -> Self::Output { unreachable!() 





















}
}

impl AddAssign<&Gt> for Gt {
    #[inline]
    fn add_assign(&mut self, rhs: &Gt) { unreachable!() 

}
}

impl SubAssign<&Gt> for Gt {
    #[inline]
    fn sub_assign(&mut self, rhs: &Gt) { unreachable!() 

}
}

impl MulAssign<&Fq> for Gt {
    #[inline]
    fn mul_assign(&mut self, rhs: &Fq) { unreachable!() 

}
}

impl_add_sub!(Gt);
impl_add_sub_assign!(Gt);
impl_mul!(Gt, Fq);
impl_mul_assign!(Gt, Fq);

impl<T> Sum<T> for Gt
where
    T: Borrow<Gt>,
{
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = T>,
    { unreachable!() 

}
}

impl Group for Gt {
    type Scalar = Fq;

    fn random(mut rng: impl RngCore) -> Self { unreachable!() 











}

    /// Returns the group identity, which is $1$.
    fn identity() -> Self {
        Gt(Fp12::ONE)
    }

    fn generator() -> Self { unreachable!() 



















































































































}

    fn is_identity(&self) -> Choice {
        self.0.ct_eq(&Self::identity().0)
    }

    fn double(&self) -> Self { unreachable!() 

}
}

#[cfg(test)]
impl Gt {
    fn is_in_subgroup(&self) -> bool {
        unsafe { blst_fp12_in_group(&(self.0).0) }
    }
}

#[cfg(test)]
mod tests {
    use group::{prime::PrimeCurveAffine, Curve};
    use pairing::{Engine, MillerLoopResult, MultiMillerLoop};
    use rand_core::SeedableRng;
    use rand_xorshift::XorShiftRng;

    use super::*;
    use crate::bls12_381::{
        pairing, Bls12, G1Affine, G1Projective, G2Affine, G2Prepared, G2Projective,
    };

    #[test]
    fn test_gt_generator() {
        assert_eq!(
            Gt::generator(),
            pairing(&G1Affine::generator(), &G2Affine::generator()),
        );
    }

    #[test]
    fn test_gt_bilinearity() {
        let a = Fq::from_u64s_le(&[1, 2, 3, 4]).unwrap().invert().unwrap().square();
        let b = Fq::from_u64s_le(&[5, 6, 7, 8]).unwrap().invert().unwrap().square();
        let c = a * b;

        let g = G1Affine::from(G1Affine::generator() * a);
        let h = G2Affine::from(G2Affine::generator() * b);
        let p = pairing(&g, &h);

        assert_ne!(p, Gt::identity());
        assert_eq!(
            p,
            pairing(
                &G1Affine::from(G1Affine::generator() * c),
                &G2Affine::generator()
            ),
        );
        assert_eq!(
            p,
            pairing(&G1Affine::generator(), &G2Affine::generator()) * c
        );
    }

    #[test]
    fn test_gt_unitary() {
        let g = G1Affine::generator();
        let h = G2Affine::generator();
        let p = -pairing(&g, &h);
        let q = pairing(&g, &-h);
        let r = pairing(&-g, &h);

        assert_eq!(p, q);
        assert_eq!(q, r);
    }

    #[test]
    fn test_multi_miller_loop() {
        let a1 = G1Affine::generator();
        let b1 = G2Affine::generator();

        let a2 = G1Affine::from(
            G1Affine::generator()
                * Fq::from_u64s_le(&[1, 2, 3, 4]).unwrap().invert().unwrap().square(),
        );
        let b2 = G2Affine::from(
            G2Affine::generator()
                * Fq::from_u64s_le(&[4, 2, 2, 4]).unwrap().invert().unwrap().square(),
        );

        let a3 = G1Affine::identity();
        let b3 = G2Affine::from(
            G2Affine::generator()
                * Fq::from_u64s_le(&[9, 2, 2, 4]).unwrap().invert().unwrap().square(),
        );

        let a4 = G1Affine::from(
            G1Affine::generator()
                * Fq::from_u64s_le(&[5, 5, 5, 5]).unwrap().invert().unwrap().square(),
        );
        let b4 = G2Affine::identity();

        let a5 = G1Affine::from(
            G1Affine::generator()
                * Fq::from_u64s_le(&[323, 32, 3, 1]).unwrap().invert().unwrap().square(),
        );
        let b5 = G2Affine::from(
            G2Affine::generator()
                * Fq::from_u64s_le(&[4, 2, 2, 9099]).unwrap().invert().unwrap().square(),
        );

        let b1_prepared = G2Prepared::from(b1);
        let b2_prepared = G2Prepared::from(b2);
        let b3_prepared = G2Prepared::from(b3);
        let b4_prepared = G2Prepared::from(b4);
        let b5_prepared = G2Prepared::from(b5);

        let expected = Bls12::pairing(&a1, &b1)
            + Bls12::pairing(&a2, &b2)
            + Bls12::pairing(&a3, &b3)
            + Bls12::pairing(&a4, &b4)
            + Bls12::pairing(&a5, &b5);

        let test = <Bls12 as MultiMillerLoop>::multi_miller_loop(&[
            (&a1, &b1_prepared),
            (&a2, &b2_prepared),
            (&a3, &b3_prepared),
            (&a4, &b4_prepared),
            (&a5, &b5_prepared),
        ])
        .final_exponentiation();

        assert_eq!(expected, test);
    }

    #[test]
    fn gt_subgroup() {
        let mut rng = XorShiftRng::from_seed([
            0x59, 0x62, 0xbe, 0x5d, 0x76, 0x3d, 0x31, 0x8d, 0x17, 0xdb, 0x37, 0x32, 0x54, 0x06,
            0xbc, 0xe5,
        ]);
        let p = G1Projective::random(&mut rng).to_affine();
        let q = G2Projective::random(&mut rng).to_affine();
        let a = pairing(&p, &q);
        assert!(a.is_in_subgroup());
    }
}
