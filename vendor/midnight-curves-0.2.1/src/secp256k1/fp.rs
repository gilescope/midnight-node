use core::convert::TryInto;

// use ff::PrimeField;
use rand_core::RngCore;
use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, CtOption};

// Output of halo2derive 0.2.0 for the invocation below, checked in so the crate no longer
// needs that proc-macro (and syn 1). Token-identical to the macro output, except: the macro's
// tokens were edition 2021 and this crate is 2018, so array `.into_iter()` (by value in 2021,
// by reference in 2018) is spelled `IntoIterator::into_iter(..)`, its 2021 meaning.
//
// impl_field!(
//     secp256k1_base,
//     Fp,
//     modulus = "fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f",
//     mul_gen = "3",
//     zeta = "7ae96a2b657c07106e64479eac3434e99cf0497512f58995c1396c28719501ee",
//     from_uniform = [48, 64],
//     endian = "little",
// );
impl Fp {
    #[inline(always)]
    pub const fn add(&self, rhs: &Self) -> Self {
        use crate::arithmetic::{adc, sbb};
        let (d_0, carry) = adc(self.0[0usize], rhs.0[0usize], 0);
        let (d_1, carry) = adc(self.0[1usize], rhs.0[1usize], carry);
        let (d_2, carry) = adc(self.0[2usize], rhs.0[2usize], carry);
        let (d_3, carry) = adc(self.0[3usize], rhs.0[3usize], carry);
        let (d_0, borrow) = sbb(d_0, Self::MODULUS_LIMBS[0usize], 0);
        let (d_1, borrow) = sbb(d_1, Self::MODULUS_LIMBS[1usize], borrow);
        let (d_2, borrow) = sbb(d_2, Self::MODULUS_LIMBS[2usize], borrow);
        let (d_3, borrow) = sbb(d_3, Self::MODULUS_LIMBS[3usize], borrow);
        let (_, borrow) = sbb(carry, 0, borrow);
        let (d_0, carry) = adc(d_0, Self::MODULUS_LIMBS[0usize] & borrow, 0);
        let (d_1, carry) = adc(d_1, Self::MODULUS_LIMBS[1usize] & borrow, carry);
        let (d_2, carry) = adc(d_2, Self::MODULUS_LIMBS[2usize] & borrow, carry);
        let (d_3, _) = adc(d_3, Self::MODULUS_LIMBS[3usize] & borrow, carry);
        Fp([d_0, d_1, d_2, d_3])
    }
    #[inline]
    pub const fn double(&self) -> Self {
        self.add(self)
    }
    #[inline(always)]
    pub const fn sub(&self, rhs: &Self) -> Self {
        use crate::arithmetic::{adc, sbb};
        let (d_0, borrow) = sbb(self.0[0usize], rhs.0[0usize], 0);
        let (d_1, borrow) = sbb(self.0[1usize], rhs.0[1usize], borrow);
        let (d_2, borrow) = sbb(self.0[2usize], rhs.0[2usize], borrow);
        let (d_3, borrow) = sbb(self.0[3usize], rhs.0[3usize], borrow);
        let (d_0, carry) = adc(d_0, Self::MODULUS_LIMBS[0usize] & borrow, 0);
        let (d_1, carry) = adc(d_1, Self::MODULUS_LIMBS[1usize] & borrow, carry);
        let (d_2, carry) = adc(d_2, Self::MODULUS_LIMBS[2usize] & borrow, carry);
        let (d_3, _) = adc(d_3, Self::MODULUS_LIMBS[3usize] & borrow, carry);
        Fp([d_0, d_1, d_2, d_3])
    }
    #[inline(always)]
    pub const fn neg(&self) -> Self {
        use crate::arithmetic::{adc, sbb};
        let (d_0, borrow) = sbb(Self::MODULUS_LIMBS[0usize], self.0[0usize], 0);
        let (d_1, borrow) = sbb(Self::MODULUS_LIMBS[1usize], self.0[1usize], borrow);
        let (d_2, borrow) = sbb(Self::MODULUS_LIMBS[2usize], self.0[2usize], borrow);
        let (d_3, _) = sbb(Self::MODULUS_LIMBS[3usize], self.0[3usize], borrow);
        let mask = (((self.0[0usize] | self.0[1usize] | self.0[2usize] | self.0[3usize]) == 0)
            as u64)
            .wrapping_sub(1);
        Fp([d_0 & mask, d_1 & mask, d_2 & mask, d_3 & mask])
    }
    #[inline(always)]
    pub const fn mul(&self, rhs: &Self) -> Self {
        use crate::arithmetic::{adc, sbb, mac};
        let (r_0, carry) = mac(0, self.0[0usize], rhs.0[0usize], 0);
        let (r_1, carry) = mac(0, self.0[0usize], rhs.0[1usize], carry);
        let (r_2, carry) = mac(0, self.0[0usize], rhs.0[2usize], carry);
        let (r_3, r_4) = mac(0, self.0[0usize], rhs.0[3usize], carry);
        let (r_1, carry) = mac(r_1, self.0[1usize], rhs.0[0usize], 0);
        let (r_2, carry) = mac(r_2, self.0[1usize], rhs.0[1usize], carry);
        let (r_3, carry) = mac(r_3, self.0[1usize], rhs.0[2usize], carry);
        let (r_4, r_5) = mac(r_4, self.0[1usize], rhs.0[3usize], carry);
        let (r_2, carry) = mac(r_2, self.0[2usize], rhs.0[0usize], 0);
        let (r_3, carry) = mac(r_3, self.0[2usize], rhs.0[1usize], carry);
        let (r_4, carry) = mac(r_4, self.0[2usize], rhs.0[2usize], carry);
        let (r_5, r_6) = mac(r_5, self.0[2usize], rhs.0[3usize], carry);
        let (r_3, carry) = mac(r_3, self.0[3usize], rhs.0[0usize], 0);
        let (r_4, carry) = mac(r_4, self.0[3usize], rhs.0[1usize], carry);
        let (r_5, carry) = mac(r_5, self.0[3usize], rhs.0[2usize], carry);
        let (r_6, r_7) = mac(r_6, self.0[3usize], rhs.0[3usize], carry);
        Fp::montgomery_reduce(&[r_0, r_1, r_2, r_3, r_4, r_5, r_6, r_7])
    }
    #[inline(always)]
    pub const fn square(&self) -> Self {
        use crate::arithmetic::{adc, sbb, mac};
        let (r_1, carry) = mac(0, self.0[0usize], self.0[1usize], 0);
        let (r_2, carry) = mac(0, self.0[0usize], self.0[2usize], carry);
        let (r_3, r_4) = mac(0, self.0[0usize], self.0[3usize], carry);
        let (r_3, carry) = mac(r_3, self.0[1usize], self.0[2usize], 0);
        let (r_4, r_5) = mac(r_4, self.0[1usize], self.0[3usize], carry);
        let (r_5, r_6) = mac(r_5, self.0[2usize], self.0[3usize], 0);
        let r_7 = r_6 >> 63;
        let r_6 = (r_6 << 1) | (r_5 >> 63);
        let r_5 = (r_5 << 1) | (r_4 >> 63);
        let r_4 = (r_4 << 1) | (r_3 >> 63);
        let r_3 = (r_3 << 1) | (r_2 >> 63);
        let r_2 = (r_2 << 1) | (r_1 >> 63);
        let r_1 = (r_1 << 1);
        let (r_0, carry) = mac(0, self.0[0usize], self.0[0usize], 0);
        let (r_1, carry) = adc(0, r_1, carry);
        let (r_2, carry) = mac(r_2, self.0[1usize], self.0[1usize], carry);
        let (r_3, carry) = adc(0, r_3, carry);
        let (r_4, carry) = mac(r_4, self.0[2usize], self.0[2usize], carry);
        let (r_5, carry) = adc(0, r_5, carry);
        let (r_6, carry) = mac(r_6, self.0[3usize], self.0[3usize], carry);
        let (r_7, _) = adc(0, r_7, carry);
        Fp::montgomery_reduce(&[r_0, r_1, r_2, r_3, r_4, r_5, r_6, r_7])
    }
    #[inline(always)]
    pub(crate) const fn montgomery_reduce(r: &[u64; 8usize]) -> Self {
        use crate::arithmetic::{adc, sbb, mac};
        let k = r[0].wrapping_mul(15580212934572586289u64);
        let (_, carry) = mac(r[0usize], k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_1, carry) = mac(r[1usize], k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_2, carry) = mac(r[2usize], k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_3, carry) = mac(r[3usize], k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_4, carry2) = adc(r[4usize], 0, carry);
        let k = r_1.wrapping_mul(15580212934572586289u64);
        let (_, carry) = mac(r_1, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_2, carry) = mac(r_2, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_3, carry) = mac(r_3, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_5, carry2) = adc(r[5usize], carry2, carry);
        let k = r_2.wrapping_mul(15580212934572586289u64);
        let (_, carry) = mac(r_2, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_3, carry) = mac(r_3, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_5, carry) = mac(r_5, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_6, carry2) = adc(r[6usize], carry2, carry);
        let k = r_3.wrapping_mul(15580212934572586289u64);
        let (_, carry) = mac(r_3, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_5, carry) = mac(r_5, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_6, carry) = mac(r_6, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_7, carry2) = adc(r[7usize], carry2, carry);
        let (d_0, borrow) = sbb(r_4, Self::MODULUS_LIMBS[0usize], 0);
        let (d_1, borrow) = sbb(r_5, Self::MODULUS_LIMBS[1usize], borrow);
        let (d_2, borrow) = sbb(r_6, Self::MODULUS_LIMBS[2usize], borrow);
        let (d_3, borrow) = sbb(r_7, Self::MODULUS_LIMBS[3usize], borrow);
        let (_, borrow) = sbb(carry2, 0, borrow);
        let (d_0, carry) = adc(d_0, Self::MODULUS_LIMBS[0usize] & borrow, 0);
        let (d_1, carry) = adc(d_1, Self::MODULUS_LIMBS[1usize] & borrow, carry);
        let (d_2, carry) = adc(d_2, Self::MODULUS_LIMBS[2usize] & borrow, carry);
        let (d_3, _) = adc(d_3, Self::MODULUS_LIMBS[3usize] & borrow, carry);
        Fp([d_0, d_1, d_2, d_3])
    }
    #[inline(always)]
    pub(crate) const fn from_mont(&self) -> [u64; 4usize] {
        use crate::arithmetic::{adc, sbb, mac};
        let k = self.0[0].wrapping_mul(15580212934572586289u64);
        let (_, r_0) = mac(self.0[0usize], k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_1, r_0) = mac(self.0[1usize], k, Self::MODULUS_LIMBS[1usize], r_0);
        let (r_2, r_0) = mac(self.0[2usize], k, Self::MODULUS_LIMBS[2usize], r_0);
        let (r_3, r_0) = mac(self.0[3usize], k, Self::MODULUS_LIMBS[3usize], r_0);
        let k = r_1.wrapping_mul(15580212934572586289u64);
        let (_, r_1) = mac(r_1, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_2, r_1) = mac(r_2, k, Self::MODULUS_LIMBS[1usize], r_1);
        let (r_3, r_1) = mac(r_3, k, Self::MODULUS_LIMBS[2usize], r_1);
        let (r_0, r_1) = mac(r_0, k, Self::MODULUS_LIMBS[3usize], r_1);
        let k = r_2.wrapping_mul(15580212934572586289u64);
        let (_, r_2) = mac(r_2, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_3, r_2) = mac(r_3, k, Self::MODULUS_LIMBS[1usize], r_2);
        let (r_0, r_2) = mac(r_0, k, Self::MODULUS_LIMBS[2usize], r_2);
        let (r_1, r_2) = mac(r_1, k, Self::MODULUS_LIMBS[3usize], r_2);
        let k = r_3.wrapping_mul(15580212934572586289u64);
        let (_, r_3) = mac(r_3, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_0, r_3) = mac(r_0, k, Self::MODULUS_LIMBS[1usize], r_3);
        let (r_1, r_3) = mac(r_1, k, Self::MODULUS_LIMBS[2usize], r_3);
        let (r_2, r_3) = mac(r_2, k, Self::MODULUS_LIMBS[3usize], r_3);
        Fp([r_0, r_1, r_2, r_3]).sub(&Fp(Self::MODULUS_LIMBS)).0
    }
}
impl Fp {
    #[inline(always)]
    pub(crate) const fn sub_const(&self, rhs: &Self) -> Self {
        use crate::arithmetic::{adc, sbb};
        let (d_0, borrow) = sbb(self.0[0usize], rhs.0[0usize], 0);
        let (d_1, borrow) = sbb(self.0[1usize], rhs.0[1usize], borrow);
        let (d_2, borrow) = sbb(self.0[2usize], rhs.0[2usize], borrow);
        let (d_3, borrow) = sbb(self.0[3usize], rhs.0[3usize], borrow);
        let (d_0, carry) = adc(d_0, Self::MODULUS_LIMBS[0usize] & borrow, 0);
        let (d_1, carry) = adc(d_1, Self::MODULUS_LIMBS[1usize] & borrow, carry);
        let (d_2, carry) = adc(d_2, Self::MODULUS_LIMBS[2usize] & borrow, carry);
        let (d_3, _) = adc(d_3, Self::MODULUS_LIMBS[3usize] & borrow, carry);
        Fp([d_0, d_1, d_2, d_3])
    }
    #[inline(always)]
    pub(crate) const fn mul_const(&self, rhs: &Self) -> Self {
        use crate::arithmetic::{adc, sbb, mac};
        let (r_0, carry) = mac(0, self.0[0usize], rhs.0[0usize], 0);
        let (r_1, carry) = mac(0, self.0[0usize], rhs.0[1usize], carry);
        let (r_2, carry) = mac(0, self.0[0usize], rhs.0[2usize], carry);
        let (r_3, r_4) = mac(0, self.0[0usize], rhs.0[3usize], carry);
        let (r_1, carry) = mac(r_1, self.0[1usize], rhs.0[0usize], 0);
        let (r_2, carry) = mac(r_2, self.0[1usize], rhs.0[1usize], carry);
        let (r_3, carry) = mac(r_3, self.0[1usize], rhs.0[2usize], carry);
        let (r_4, r_5) = mac(r_4, self.0[1usize], rhs.0[3usize], carry);
        let (r_2, carry) = mac(r_2, self.0[2usize], rhs.0[0usize], 0);
        let (r_3, carry) = mac(r_3, self.0[2usize], rhs.0[1usize], carry);
        let (r_4, carry) = mac(r_4, self.0[2usize], rhs.0[2usize], carry);
        let (r_5, r_6) = mac(r_5, self.0[2usize], rhs.0[3usize], carry);
        let (r_3, carry) = mac(r_3, self.0[3usize], rhs.0[0usize], 0);
        let (r_4, carry) = mac(r_4, self.0[3usize], rhs.0[1usize], carry);
        let (r_5, carry) = mac(r_5, self.0[3usize], rhs.0[2usize], carry);
        let (r_6, r_7) = mac(r_6, self.0[3usize], rhs.0[3usize], carry);
        Fp::montgomery_reduce_const(&[r_0, r_1, r_2, r_3, r_4, r_5, r_6, r_7])
    }
    #[inline(always)]
    pub(crate) const fn montgomery_reduce_const(r: &[u64; 8usize]) -> Self {
        use crate::arithmetic::{adc, sbb, mac};
        let k = r[0].wrapping_mul(15580212934572586289u64);
        let (_, carry) = mac(r[0usize], k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_1, carry) = mac(r[1usize], k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_2, carry) = mac(r[2usize], k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_3, carry) = mac(r[3usize], k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_4, carry2) = adc(r[4usize], 0, carry);
        let k = r_1.wrapping_mul(15580212934572586289u64);
        let (_, carry) = mac(r_1, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_2, carry) = mac(r_2, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_3, carry) = mac(r_3, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_5, carry2) = adc(r[5usize], carry2, carry);
        let k = r_2.wrapping_mul(15580212934572586289u64);
        let (_, carry) = mac(r_2, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_3, carry) = mac(r_3, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_5, carry) = mac(r_5, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_6, carry2) = adc(r[6usize], carry2, carry);
        let k = r_3.wrapping_mul(15580212934572586289u64);
        let (_, carry) = mac(r_3, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_5, carry) = mac(r_5, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_6, carry) = mac(r_6, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_7, carry2) = adc(r[7usize], carry2, carry);
        let (d_0, borrow) = sbb(r_4, Self::MODULUS_LIMBS[0usize], 0);
        let (d_1, borrow) = sbb(r_5, Self::MODULUS_LIMBS[1usize], borrow);
        let (d_2, borrow) = sbb(r_6, Self::MODULUS_LIMBS[2usize], borrow);
        let (d_3, borrow) = sbb(r_7, Self::MODULUS_LIMBS[3usize], borrow);
        let (_, borrow) = sbb(carry2, 0, borrow);
        let (d_0, carry) = adc(d_0, Self::MODULUS_LIMBS[0usize] & borrow, 0);
        let (d_1, carry) = adc(d_1, Self::MODULUS_LIMBS[1usize] & borrow, carry);
        let (d_2, carry) = adc(d_2, Self::MODULUS_LIMBS[2usize] & borrow, carry);
        let (d_3, _) = adc(d_3, Self::MODULUS_LIMBS[3usize] & borrow, carry);
        Fp([d_0, d_1, d_2, d_3])
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Fp(#[doc(hidden)] pub [u64; 4usize]);
impl core::fmt::Debug for Fp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 







}
}
impl ConstantTimeEq for Fp {
    fn ct_eq(&self, other: &Self) -> Choice { unreachable!() 






}
}
impl ConditionallySelectable for Fp {
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self { unreachable!() 






}
}
impl core::cmp::PartialOrd for Fp {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> { unreachable!() 

}
}
impl core::cmp::Ord for Fp {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering { unreachable!() 












}
}
impl<T: ::core::borrow::Borrow<Fp>> ::core::iter::Sum<T> for Fp {
    fn sum<I: Iterator<Item = T>>(iter: I) -> Self { unreachable!() 

}
}
impl<T: ::core::borrow::Borrow<Fp>> ::core::iter::Product<T> for Fp {
    fn product<I: Iterator<Item = T>>(iter: I) -> Self { unreachable!() 

}
}
impl crate::serde::endian::EndianRepr for Fp {
    const ENDIAN: crate::serde::endian::Endian = crate::serde::endian::Endian::LE;
    fn to_bytes(&self) -> Vec<u8> { unreachable!() 

}
    fn from_bytes(bytes: &[u8]) -> subtle::CtOption<Self> { unreachable!() 

}
}
impl Fp {
    pub const SIZE: usize = 4usize * 8;
    pub const NUM_LIMBS: usize = 4usize;
    pub(crate) const MODULUS_LIMBS: [u64; Self::NUM_LIMBS] = [
        18446744069414583343u64,
        18446744073709551615u64,
        18446744073709551615u64,
        18446744073709551615u64,
    ];
    pub(crate) const MODULUS_LIMBS_32: [u32; Self::NUM_LIMBS * 2] = [
        4294966319u32,
        4294967294u32,
        4294967295u32,
        4294967295u32,
        4294967295u32,
        4294967295u32,
        4294967295u32,
        4294967295u32,
    ];
    const R: Self = Self([4294968273u64, 0u64, 0u64, 0u64]);
    const R2: Self = Self([8392367050913u64, 1u64, 0u64, 0u64]);
    const R3: Self = Self([12299013446825585u64, 4294970227u64, 0u64, 0u64]);
    #[doc = r" Returns zero, the additive identity."]
    #[inline(always)]
    pub const fn zero() -> Fp {
        Fp([0; Self::NUM_LIMBS])
    }
    #[doc = r" Returns one, the multiplicative identity."]
    #[inline(always)]
    pub const fn one() -> Fp {
        Self::R
    }
    #[doc = r" Converts from an integer represented in little endian"]
    #[doc = r" into its (congruent) `$field` representation."]
    pub const fn from_raw(val: [u64; Self::NUM_LIMBS]) -> Self {
        Self(val).mul_const(&Self::R2)
    }
    #[doc = r" Attempts to convert a <#endian>-endian byte representation of"]
    #[doc = r" a scalar into a `$field`, failing if the input is not canonical."]
    pub fn from_bytes(bytes: &[u8; Self::SIZE]) -> subtle::CtOption<Self> { unreachable!() 







}
    #[doc = r" Converts an element of `$field` into a byte representation in"]
    #[doc = r" <#endian>-endian byte order."]
    pub fn to_bytes(&self) -> [u8; Self::SIZE] { unreachable!() 





}
    #[inline(always)]
    fn jacobi(&self) -> i64 {
        crate::ff_ext::jacobi::jacobi::<5usize>(
            &self.0,
            &[
                18446744069414583343u64,
                18446744073709551615u64,
                18446744073709551615u64,
                18446744073709551615u64,
            ],
        )
    }
    #[inline(always)]
    pub(crate) fn is_less_than_modulus(limbs: &[u64; Self::NUM_LIMBS]) -> bool {
        let borrow = limbs.iter().enumerate().fold(0, |borrow, (i, limb)| {
            crate::arithmetic::sbb(*limb, Self::MODULUS_LIMBS[i], borrow).1
        });
        (borrow as u8) & 1 == 1
    }
    #[doc = r" Returns whether or not this element is strictly lexicographically"]
    #[doc = r" larger than its negation."]
    pub fn lexicographically_largest(&self) -> Choice { unreachable!() 











}
}
impl ff::Field for Fp {
    const ZERO: Self = Self::zero();
    const ONE: Self = Self::one();
    fn random(mut rng: impl RngCore) -> Self { unreachable!() 



}
    #[inline(always)]
    #[must_use]
    fn double(&self) -> Self {
        self.double()
    }
    #[inline(always)]
    #[must_use]
    fn square(&self) -> Self {
        self.square()
    }
    #[inline(always)]
    fn invert(&self) -> CtOption<Self> {
        const BYINVERTOR: crate::ff_ext::inverse::BYInverter<6usize> =
            crate::ff_ext::inverse::BYInverter::<6usize>::new(
                &[
                    18446744069414583343u64,
                    18446744073709551615u64,
                    18446744073709551615u64,
                    18446744073709551615u64,
                ],
                &[8392367050913u64, 1u64, 0u64, 0u64],
            );
        if let Some(inverse) = BYINVERTOR.invert::<{ Self::NUM_LIMBS }>(&self.0) {
            subtle::CtOption::new(Self(inverse), subtle::Choice::from(1))
        } else {
            subtle::CtOption::new(Self::zero(), subtle::Choice::from(0))
        }
    }
    fn sqrt(&self) -> subtle::CtOption<Self> { unreachable!() 








}
    fn sqrt_ratio(num: &Self, div: &Self) -> (Choice, Self) { unreachable!() 

}
}
impl From<Fp> for crate::serde::Repr<{ Fp::SIZE }> {
    fn from(value: Fp) -> crate::serde::Repr<{ Fp::SIZE }> { unreachable!() 


}
}
impl<'a> From<&'a Fp> for crate::serde::Repr<{ Fp::SIZE }> {
    fn from(value: &'a Fp) -> crate::serde::Repr<{ Fp::SIZE }> { unreachable!() 


}
}
impl ff::PrimeField for Fp {
    const NUM_BITS: u32 = 256u32;
    const CAPACITY: u32 = 256u32 - 1;
    const TWO_INV: Self = Self([0u64, 0u64, 0u64, 9223372036854775808u64]);
    const MULTIPLICATIVE_GENERATOR: Self = Self([12884904819u64, 0u64, 0u64, 0u64]);
    const S: u32 = 1u32;
    const ROOT_OF_UNITY: Self = Self([
        18446744065119615070u64,
        18446744073709551615u64,
        18446744073709551615u64,
        18446744073709551615u64,
    ]);
    const ROOT_OF_UNITY_INV: Self = Self([
        18446744065119615070u64,
        18446744073709551615u64,
        18446744073709551615u64,
        18446744073709551615u64,
    ]);
    const DELTA: Self = Self([38654714457u64, 0u64, 0u64, 0u64]);
    const MODULUS: &'static str =
        "0xfffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f";
    type Repr = crate::serde::Repr<{ Fp::SIZE }>;
    fn from_u128(v: u128) -> Self { unreachable!() 









}
    fn from_repr(repr: Self::Repr) -> subtle::CtOption<Self> { unreachable!() 






}
    fn to_repr(&self) -> Self::Repr {
        use crate::serde::endian::Endian;
        let el = self.from_mont();
        let mut res = [0; 32usize];
        crate::serde::endian::Endian::LE.to_bytes(&mut res, &el);
        res.into()
    }
    fn is_odd(&self) -> Choice { unreachable!() 

}
}
impl crate::serde::SerdeObject for Fp {
    fn from_raw_bytes_unchecked(bytes: &[u8]) -> Self { unreachable!() 





}
    fn from_raw_bytes(bytes: &[u8]) -> Option<Self> { unreachable!() 





}
    #[cfg(feature = "std")]
    fn to_raw_bytes(&self) -> Vec<u8> { unreachable!() 





}
    #[cfg(feature = "std")]
    fn read_raw_unchecked<R: std::io::Read>(reader: &mut R) -> Self { unreachable!() 






}
    #[cfg(feature = "std")]
    fn read_raw<R: std::io::Read>(reader: &mut R) -> std::io::Result<Self> { unreachable!() 















}
    #[cfg(feature = "std")]
    fn write_raw<W: std::io::Write>(&self, writer: &mut W) -> std::io::Result<()> { unreachable!() 




}
}
impl ff::FromUniformBytes<48usize> for Fp {
    fn from_uniform_bytes(bytes: &[u8; 48usize]) -> Self { unreachable!() 
















}
}
impl ff::FromUniformBytes<64usize> for Fp {
    fn from_uniform_bytes(bytes: &[u8; 64usize]) -> Self { unreachable!() 
















}
}
impl ff::WithSmallOrderMulGroup<3> for Fp {
    const ZETA: Self = Self([
        6387289667796044110u64,
        287633767014301871u64,
        17936018142961481989u64,
        8811915745022393683u64,
    ]);
}

crate::extend_field_legendre!(Fp);
crate::impl_binops_calls!(Fp);
crate::impl_binops_additive!(Fp, Fp);
crate::impl_binops_multiplicative!(Fp, Fp);
crate::field_bits!(Fp);
crate::serialize_deserialize_primefield!(Fp);
crate::impl_from_u64!(Fp);
crate::impl_from_bool!(Fp);

#[cfg(test)]
mod test {
    use super::*;
    crate::field_testing_suite!(Fp, "field_arithmetic");
    crate::field_testing_suite!(Fp, "conversion");
    crate::field_testing_suite!(Fp, "serdeobject");
    crate::field_testing_suite!(Fp, "quadratic_residue");
    crate::field_testing_suite!(Fp, "bits");
    crate::field_testing_suite!(Fp, "constants");
    crate::field_testing_suite!(Fp, "sqrt");
    crate::field_testing_suite!(Fp, "zeta");
    crate::field_testing_suite!(Fp, "from_uniform_bytes", 48, 64);
}
