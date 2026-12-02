use core::convert::TryInto;

use rand_core::RngCore;
use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, CtOption};

// Output of halo2derive 0.2.0 for the invocation below, checked in so the crate no longer
// needs that proc-macro (and syn 1). Token-identical to the macro output, except: the macro's
// tokens were edition 2021 and this crate is 2018, so array `.into_iter()` (by value in 2021,
// by reference in 2018) is spelled `IntoIterator::into_iter(..)`, its 2021 meaning.
//
// impl_field!(
//     secp256k1_scalar,
//     Fq,
//     modulus = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141",
//     mul_gen = "7",
//     zeta = "5363ad4cc05c30e0a5261c028812645a122e22ea20816678df02967c1b23bd72",
//     from_uniform = [48, 64],
//     endian = "little",
// );
impl Fq {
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
        Fq([d_0, d_1, d_2, d_3])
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
        Fq([d_0, d_1, d_2, d_3])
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
        Fq([d_0 & mask, d_1 & mask, d_2 & mask, d_3 & mask])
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
        Fq::montgomery_reduce(&[r_0, r_1, r_2, r_3, r_4, r_5, r_6, r_7])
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
        Fq::montgomery_reduce(&[r_0, r_1, r_2, r_3, r_4, r_5, r_6, r_7])
    }
    #[inline(always)]
    pub(crate) const fn montgomery_reduce(r: &[u64; 8usize]) -> Self {
        use crate::arithmetic::{adc, sbb, mac};
        let k = r[0].wrapping_mul(5408259542528602431u64);
        let (_, carry) = mac(r[0usize], k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_1, carry) = mac(r[1usize], k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_2, carry) = mac(r[2usize], k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_3, carry) = mac(r[3usize], k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_4, carry2) = adc(r[4usize], 0, carry);
        let k = r_1.wrapping_mul(5408259542528602431u64);
        let (_, carry) = mac(r_1, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_2, carry) = mac(r_2, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_3, carry) = mac(r_3, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_5, carry2) = adc(r[5usize], carry2, carry);
        let k = r_2.wrapping_mul(5408259542528602431u64);
        let (_, carry) = mac(r_2, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_3, carry) = mac(r_3, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_5, carry) = mac(r_5, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_6, carry2) = adc(r[6usize], carry2, carry);
        let k = r_3.wrapping_mul(5408259542528602431u64);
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
        Fq([d_0, d_1, d_2, d_3])
    }
    #[inline(always)]
    pub(crate) const fn from_mont(&self) -> [u64; 4usize] {
        use crate::arithmetic::{adc, sbb, mac};
        let k = self.0[0].wrapping_mul(5408259542528602431u64);
        let (_, r_0) = mac(self.0[0usize], k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_1, r_0) = mac(self.0[1usize], k, Self::MODULUS_LIMBS[1usize], r_0);
        let (r_2, r_0) = mac(self.0[2usize], k, Self::MODULUS_LIMBS[2usize], r_0);
        let (r_3, r_0) = mac(self.0[3usize], k, Self::MODULUS_LIMBS[3usize], r_0);
        let k = r_1.wrapping_mul(5408259542528602431u64);
        let (_, r_1) = mac(r_1, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_2, r_1) = mac(r_2, k, Self::MODULUS_LIMBS[1usize], r_1);
        let (r_3, r_1) = mac(r_3, k, Self::MODULUS_LIMBS[2usize], r_1);
        let (r_0, r_1) = mac(r_0, k, Self::MODULUS_LIMBS[3usize], r_1);
        let k = r_2.wrapping_mul(5408259542528602431u64);
        let (_, r_2) = mac(r_2, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_3, r_2) = mac(r_3, k, Self::MODULUS_LIMBS[1usize], r_2);
        let (r_0, r_2) = mac(r_0, k, Self::MODULUS_LIMBS[2usize], r_2);
        let (r_1, r_2) = mac(r_1, k, Self::MODULUS_LIMBS[3usize], r_2);
        let k = r_3.wrapping_mul(5408259542528602431u64);
        let (_, r_3) = mac(r_3, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_0, r_3) = mac(r_0, k, Self::MODULUS_LIMBS[1usize], r_3);
        let (r_1, r_3) = mac(r_1, k, Self::MODULUS_LIMBS[2usize], r_3);
        let (r_2, r_3) = mac(r_2, k, Self::MODULUS_LIMBS[3usize], r_3);
        Fq([r_0, r_1, r_2, r_3]).sub(&Fq(Self::MODULUS_LIMBS)).0
    }
}
impl Fq {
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
        Fq([d_0, d_1, d_2, d_3])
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
        Fq::montgomery_reduce_const(&[r_0, r_1, r_2, r_3, r_4, r_5, r_6, r_7])
    }
    #[inline(always)]
    pub(crate) const fn montgomery_reduce_const(r: &[u64; 8usize]) -> Self {
        use crate::arithmetic::{adc, sbb, mac};
        let k = r[0].wrapping_mul(5408259542528602431u64);
        let (_, carry) = mac(r[0usize], k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_1, carry) = mac(r[1usize], k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_2, carry) = mac(r[2usize], k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_3, carry) = mac(r[3usize], k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_4, carry2) = adc(r[4usize], 0, carry);
        let k = r_1.wrapping_mul(5408259542528602431u64);
        let (_, carry) = mac(r_1, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_2, carry) = mac(r_2, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_3, carry) = mac(r_3, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_5, carry2) = adc(r[5usize], carry2, carry);
        let k = r_2.wrapping_mul(5408259542528602431u64);
        let (_, carry) = mac(r_2, k, Self::MODULUS_LIMBS[0usize], 0);
        let (r_3, carry) = mac(r_3, k, Self::MODULUS_LIMBS[1usize], carry);
        let (r_4, carry) = mac(r_4, k, Self::MODULUS_LIMBS[2usize], carry);
        let (r_5, carry) = mac(r_5, k, Self::MODULUS_LIMBS[3usize], carry);
        let (r_6, carry2) = adc(r[6usize], carry2, carry);
        let k = r_3.wrapping_mul(5408259542528602431u64);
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
        Fq([d_0, d_1, d_2, d_3])
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Fq(#[doc(hidden)] pub [u64; 4usize]);
impl core::fmt::Debug for Fq {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use ff::PrimeField;
        let tmp = self.to_repr();
        write!(f, "0x")?;
        for &b in tmp.as_ref().iter().rev() {
            write!(f, "{:02x}", b)?;
        }
        Ok(())
    }
}
impl ConstantTimeEq for Fq {
    fn ct_eq(&self, other: &Self) -> Choice {
        Choice::from(
            self.0
                .iter()
                .zip(other.0)
                .all(|(a, b)| bool::from(a.ct_eq(&b))) as u8,
        )
    }
}
impl ConditionallySelectable for Fq {
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self {
        let limbs = (0..4usize)
            .map(|i| u64::conditional_select(&a.0[i], &b.0[i], choice))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        Fq(limbs)
    }
}
impl core::cmp::PartialOrd for Fq {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl core::cmp::Ord for Fq {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        use ff::PrimeField;
        let left = self.to_repr();
        let right = other.to_repr();
        left.as_ref()
            .iter()
            .zip(right.as_ref().iter())
            .rev()
            .find_map(|(left_byte, right_byte)| match left_byte.cmp(right_byte) {
                core::cmp::Ordering::Equal => None,
                res => Some(res),
            })
            .unwrap_or(core::cmp::Ordering::Equal)
    }
}
impl<T: ::core::borrow::Borrow<Fq>> ::core::iter::Sum<T> for Fq {
    fn sum<I: Iterator<Item = T>>(iter: I) -> Self {
        iter.fold(Self::zero(), |acc, item| acc + item.borrow())
    }
}
impl<T: ::core::borrow::Borrow<Fq>> ::core::iter::Product<T> for Fq {
    fn product<I: Iterator<Item = T>>(iter: I) -> Self {
        iter.fold(Self::one(), |acc, item| acc * item.borrow())
    }
}
impl crate::serde::endian::EndianRepr for Fq {
    const ENDIAN: crate::serde::endian::Endian = crate::serde::endian::Endian::LE;
    fn to_bytes(&self) -> Vec<u8> {
        self.to_bytes().to_vec()
    }
    fn from_bytes(bytes: &[u8]) -> subtle::CtOption<Self> {
        Fq::from_bytes(bytes[..Fq::SIZE].try_into().unwrap())
    }
}
impl Fq {
    pub const SIZE: usize = 4usize * 8;
    pub const NUM_LIMBS: usize = 4usize;
    pub(crate) const MODULUS_LIMBS: [u64; Self::NUM_LIMBS] = [
        13822214165235122497u64,
        13451932020343611451u64,
        18446744073709551614u64,
        18446744073709551615u64,
    ];
    pub(crate) const MODULUS_LIMBS_32: [u32; Self::NUM_LIMBS * 2] = [
        3493216577u32,
        3218235020u32,
        2940772411u32,
        3132021990u32,
        4294967294u32,
        4294967295u32,
        4294967295u32,
        4294967295u32,
    ];
    const R: Self = Self([4624529908474429119u64, 4994812053365940164u64, 1u64, 0u64]);
    const R2: Self = Self([
        9902555850136342848u64,
        8364476168144746616u64,
        16616019711348246470u64,
        11342065889886772165u64,
    ]);
    const R3: Self = Self([
        8917355827099025901u64,
        6584443717562924u64,
        12804599365265044186u64,
        6151213455504249197u64,
    ]);
    #[doc = r" Returns zero, the additive identity."]
    #[inline(always)]
    pub const fn zero() -> Fq {
        Fq([0; Self::NUM_LIMBS])
    }
    #[doc = r" Returns one, the multiplicative identity."]
    #[inline(always)]
    pub const fn one() -> Fq {
        Self::R
    }
    #[doc = r" Converts from an integer represented in little endian"]
    #[doc = r" into its (congruent) `$field` representation."]
    pub const fn from_raw(val: [u64; Self::NUM_LIMBS]) -> Self {
        Self(val).mul_const(&Self::R2)
    }
    #[doc = r" Attempts to convert a <#endian>-endian byte representation of"]
    #[doc = r" a scalar into a `$field`, failing if the input is not canonical."]
    pub fn from_bytes(bytes: &[u8; Self::SIZE]) -> subtle::CtOption<Self> {
        use crate::serde::endian::EndianRepr;
        let mut el = Fq::default();
        Fq::ENDIAN.from_bytes(bytes, &mut el.0);
        subtle::CtOption::new(
            el * Self::R2,
            subtle::Choice::from(Self::is_less_than_modulus(&el.0) as u8),
        )
    }
    #[doc = r" Converts an element of `$field` into a byte representation in"]
    #[doc = r" <#endian>-endian byte order."]
    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        use crate::serde::endian::EndianRepr;
        let el = self.from_mont();
        let mut res = [0; Self::SIZE];
        Fq::ENDIAN.to_bytes(&mut res, &el);
        res.into()
    }
    #[inline(always)]
    fn jacobi(&self) -> i64 {
        crate::ff_ext::jacobi::jacobi::<5usize>(
            &self.0,
            &[
                13822214165235122497u64,
                13451932020343611451u64,
                18446744073709551614u64,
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
    pub fn lexicographically_largest(&self) -> Choice {
        const HALF_MODULUS: [u64; 4usize] = [
            16134479119472337056u64,
            6725966010171805725u64,
            18446744073709551615u64,
            9223372036854775807u64,
        ];
        let tmp = self.from_mont();
        let borrow = IntoIterator::into_iter(tmp)
            .zip(IntoIterator::into_iter(HALF_MODULUS))
            .fold(0, |borrow, (t, m)| crate::arithmetic::sbb(t, m, borrow).1);
        !Choice::from((borrow as u8) & 1)
    }
}
impl ff::Field for Fq {
    const ZERO: Self = Self::zero();
    const ONE: Self = Self::one();
    fn random(mut rng: impl RngCore) -> Self {
        let mut wide = [0u8; Self::SIZE * 2];
        rng.fill_bytes(&mut wide);
        <Fq as ff::FromUniformBytes<{ Fq::SIZE * 2 }>>::from_uniform_bytes(&wide)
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
                    13822214165235122497u64,
                    13451932020343611451u64,
                    18446744073709551614u64,
                    18446744073709551615u64,
                ],
                &[
                    9902555850136342848u64,
                    8364476168144746616u64,
                    16616019711348246470u64,
                    11342065889886772165u64,
                ],
            );
        if let Some(inverse) = BYINVERTOR.invert::<{ Self::NUM_LIMBS }>(&self.0) {
            subtle::CtOption::new(Self(inverse), subtle::Choice::from(1))
        } else {
            subtle::CtOption::new(Self::zero(), subtle::Choice::from(0))
        }
    }
    fn sqrt(&self) -> subtle::CtOption<Self> {
        ff::helpers::sqrt_tonelli_shanks(
            self,
            [
                8610782144641395842u64,
                18263606916466774336u64,
                18446744073709551615u64,
                144115188075855871u64,
            ],
        )
    }
    fn sqrt_ratio(num: &Self, div: &Self) -> (Choice, Self) {
        ff::helpers::sqrt_ratio_generic(num, div)
    }
}
impl From<Fq> for crate::serde::Repr<{ Fq::SIZE }> {
    fn from(value: Fq) -> crate::serde::Repr<{ Fq::SIZE }> {
        use ff::PrimeField;
        value.to_repr()
    }
}
impl<'a> From<&'a Fq> for crate::serde::Repr<{ Fq::SIZE }> {
    fn from(value: &'a Fq) -> crate::serde::Repr<{ Fq::SIZE }> {
        use ff::PrimeField;
        value.to_repr()
    }
}
impl ff::PrimeField for Fq {
    const NUM_BITS: u32 = 256u32;
    const CAPACITY: u32 = 256u32 - 1;
    const TWO_INV: Self = Self([0u64, 0u64, 0u64, 9223372036854775808u64]);
    const MULTIPLICATIVE_GENERATOR: Self =
        Self([13924965285611452217u64, 16516940299852029533u64, 8u64, 0u64]);
    const S: u32 = 6u32;
    const ROOT_OF_UNITY: Self = Self([
        10686182793988345348u64,
        9321468937290222068u64,
        6167691817532924179u64,
        14340218580707203894u64,
    ]);
    const ROOT_OF_UNITY_INV: Self = Self([
        12888410612933973791u64,
        4795865056953941533u64,
        16450322134298108342u64,
        13929285314034046914u64,
    ]);
    const DELTA: Self = Self([
        15644154708763466216u64,
        13266590301530449728u64,
        11845477044379734465u64,
        1801604837364175516u64,
    ]);
    const MODULUS: &'static str =
        "0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141";
    type Repr = crate::serde::Repr<{ Fq::SIZE }>;
    fn from_u128(v: u128) -> Self {
        Self::R2
            * Self(
                IntoIterator::into_iter([v as u64, (v >> 64) as u64])
                    .chain(core::iter::repeat(0))
                    .take(Self::NUM_LIMBS)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap(),
            )
    }
    fn from_repr(repr: Self::Repr) -> subtle::CtOption<Self> {
        let mut el = Fq::default();
        crate::serde::endian::Endian::LE.from_bytes(repr.as_ref(), &mut el.0);
        subtle::CtOption::new(
            el * Self::R2,
            subtle::Choice::from(Self::is_less_than_modulus(&el.0) as u8),
        )
    }
    fn to_repr(&self) -> Self::Repr {
        use crate::serde::endian::Endian;
        let el = self.from_mont();
        let mut res = [0; 32usize];
        crate::serde::endian::Endian::LE.to_bytes(&mut res, &el);
        res.into()
    }
    fn is_odd(&self) -> Choice {
        Choice::from(self.to_repr()[0] & 1)
    }
}
impl crate::serde::SerdeObject for Fq {
    fn from_raw_bytes_unchecked(bytes: &[u8]) -> Self {
        debug_assert_eq!(bytes.len(), 32usize);
        let inner = (0..4usize)
            .map(|off| { u64::from_le_bytes(bytes[off * 8..(off + 1) * 8].try_into().unwrap()) })
            .collect::<Vec<_>>();
        Self(inner.try_into().unwrap())
    }
    fn from_raw_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 32usize {
            return None;
        }
        let elt = Self::from_raw_bytes_unchecked(bytes);
        Self::is_less_than_modulus(&elt.0).then(|| elt)
    }
    #[cfg(feature = "std")]
    fn to_raw_bytes(&self) -> Vec<u8> {
        let mut res = Vec::with_capacity(4usize * 4);
        for limb in self.0.iter() {
            res.extend_from_slice(&limb.to_le_bytes());
        }
        res
    }
    #[cfg(feature = "std")]
    fn read_raw_unchecked<R: std::io::Read>(reader: &mut R) -> Self {
        let inner = [(); 4usize].map(|_| {
            let mut buf = [0; 8];
            reader.read_exact(&mut buf).unwrap();
            u64::from_le_bytes(buf)
        });
        Self(inner)
    }
    #[cfg(feature = "std")]
    fn read_raw<R: std::io::Read>(reader: &mut R) -> std::io::Result<Self> {
        let mut inner = [0u64; 4usize];
        for limb in inner.iter_mut() {
            let mut buf = [0; 8];
            reader.read_exact(&mut buf)?;
            *limb = u64::from_le_bytes(buf);
        }
        let elt = Self(inner);
        Self::is_less_than_modulus(&elt.0)
            .then(|| elt)
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "input number is not less than field modulus",
                )
            })
    }
    #[cfg(feature = "std")]
    fn write_raw<W: std::io::Write>(&self, writer: &mut W) -> std::io::Result<()> {
        for limb in self.0.iter() {
            writer.write_all(&limb.to_le_bytes())?;
        }
        Ok(())
    }
}
impl ff::FromUniformBytes<48usize> for Fq {
    fn from_uniform_bytes(bytes: &[u8; 48usize]) -> Self {
        let mut wide = [0u8; Self::SIZE * 2];
        wide[..48usize].copy_from_slice(bytes);
        let (a0, a1) = wide.split_at(Self::SIZE);
        let a0: [u64; Self::NUM_LIMBS] = (0..Self::NUM_LIMBS)
            .map(|off| u64::from_le_bytes(a0[off * 8..(off + 1) * 8].try_into().unwrap()))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let a0 = Fq(a0);
        let a1: [u64; Self::NUM_LIMBS] = (0..Self::NUM_LIMBS)
            .map(|off| u64::from_le_bytes(a1[off * 8..(off + 1) * 8].try_into().unwrap()))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let a1 = Fq(a1);
        a0.mul_const(&Self::R2) + a1.mul_const(&Self::R3)
    }
}
impl ff::FromUniformBytes<64usize> for Fq {
    fn from_uniform_bytes(bytes: &[u8; 64usize]) -> Self {
        let mut wide = [0u8; Self::SIZE * 2];
        wide[..64usize].copy_from_slice(bytes);
        let (a0, a1) = wide.split_at(Self::SIZE);
        let a0: [u64; Self::NUM_LIMBS] = (0..Self::NUM_LIMBS)
            .map(|off| u64::from_le_bytes(a0[off * 8..(off + 1) * 8].try_into().unwrap()))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let a0 = Fq(a0);
        let a1: [u64; Self::NUM_LIMBS] = (0..Self::NUM_LIMBS)
            .map(|off| u64::from_le_bytes(a1[off * 8..(off + 1) * 8].try_into().unwrap()))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let a1 = Fq(a1);
        a0.mul_const(&Self::R2) + a1.mul_const(&Self::R3)
    }
}
impl ff::WithSmallOrderMulGroup<3> for Fq {
    const ZETA: Self = Self([
        17329265591798885534u64,
        3212165691671483468u64,
        8334304762764295569u64,
        5992109773982062137u64,
    ]);
}

crate::extend_field_legendre!(Fq);
crate::impl_binops_calls!(Fq);
crate::impl_binops_additive!(Fq, Fq);
crate::impl_binops_multiplicative!(Fq, Fq);
crate::field_bits!(Fq);
crate::serialize_deserialize_primefield!(Fq);
crate::impl_from_u64!(Fq);
crate::impl_from_bool!(Fq);

#[cfg(test)]
mod test {
    use super::*;
    crate::field_testing_suite!(Fq, "field_arithmetic");
    crate::field_testing_suite!(Fq, "conversion");
    crate::field_testing_suite!(Fq, "serdeobject");
    crate::field_testing_suite!(Fq, "quadratic_residue");
    crate::field_testing_suite!(Fq, "bits");
    crate::field_testing_suite!(Fq, "constants");
    crate::field_testing_suite!(Fq, "sqrt");
    crate::field_testing_suite!(Fq, "zeta");
    crate::field_testing_suite!(Fq, "from_uniform_bytes", 48, 64);
}
