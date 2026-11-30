#![allow(clippy::cast_ptr_alignment)]

#[cfg(target_arch = "x86")]
use core::arch::x86::*;

#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

use core::convert::TryInto;

#[derive(Clone)]
pub(crate) struct State<const ROUNDS: usize> {
    a: __m128i,
    b: __m128i,
    c: __m128i,
    d: __m128i,
}

#[repr(align(16))]
pub struct Align128([u32; 4]);

impl Align128 {
    pub fn zero() -> Self { unreachable!() 

}

    #[inline]
    fn to_m128i(&self) -> __m128i { unreachable!() 

}

    #[inline]
    fn from_m128i(&mut self, v: __m128i) { unreachable!() 

}
}

macro_rules! swizzle {
    ($b: expr, $c: expr, $d: expr) => {
        $b = _mm_shuffle_epi32($b, 0b00111001); // <<< 8
        $c = _mm_shuffle_epi32($c, 0b01001110); // <<< 16
        $d = _mm_shuffle_epi32($d, 0b10010011); // <<< 24
    };
}

macro_rules! add_rotate_xor {
    ($a: expr, $b: expr, $c: expr, $d: literal) => {
        // a += b; c ^= a; c <<<= d;
        $a = _mm_add_epi32($a, $b);
        $c = _mm_xor_si128($c, $a);
        $c = _mm_xor_si128(_mm_slli_epi32($c, $d), _mm_srli_epi32($c, 32 - $d));
    };
}

macro_rules! round {
    ($a: expr, $b: expr, $c: expr, $d: expr) => {
        add_rotate_xor!($a, $b, $d, 16);
        add_rotate_xor!($c, $d, $b, 12);
        add_rotate_xor!($a, $b, $d, 8);
        add_rotate_xor!($c, $d, $b, 7);
    };
}

impl<const ROUNDS: usize> State<ROUNDS> {
    // state initialization constant le-32bit array of b"expand 16-byte k"
    const CST16: [u32; 4] = [0x61707865, 0x3120646e, 0x79622d36, 0x6b206574];

    // state initialization constant le-32bit array of b"expand 32-byte k"
    const CST32: [u32; 4] = [0x61707865, 0x3320646e, 0x79622d32, 0x6b206574];

    // state is initialized to the following 32 bits elements:
    // C1 C2 C3 C4
    // K1 K2 K3 K4
    // K1 K2 K3 K4 (16 bytes key) or K5 K6 K7 K8 (32 bytes keys)
    // N1 N2 N3 N4 (16 bytes nonce) or 0 N1 N2 N3 (12 bytes nonce) or 0 0 N1 N2 (8 bytes nonce)

    #[inline]
    unsafe fn constant32() -> __m128i { unreachable!() 

}

    #[inline]
    unsafe fn constant16() -> __m128i { unreachable!() 

}

    #[inline]
    fn key32(key: &[u8]) -> (__m128i, __m128i, __m128i) { unreachable!() 








}

    #[inline]
    fn key16(key: &[u8]) -> (__m128i, __m128i, __m128i) { unreachable!() 


}

    #[inline]
    fn nonce(nonce: &[u8]) -> __m128i { unreachable!() 

















}

    /// Initialize the state with key and nonce
    pub(crate) fn init(key: &[u8], nonce: &[u8]) -> Self { unreachable!() 







}

    #[inline]
    pub(crate) fn rounds(&mut self) { unreachable!() 








}

    #[inline]
    pub(crate) fn increment(&mut self) { unreachable!() 








}

    #[inline]
    /// Add back the initial state
    pub(crate) fn add_back(&mut self, initial: &Self) { unreachable!() 






}

    #[inline]
    pub(crate) fn output_bytes(&self, output: &mut [u8]) { unreachable!() 








}

    #[inline]
    pub(crate) fn output_ad_bytes(&self, output: &mut [u8; 32]) { unreachable!() 






}
}
