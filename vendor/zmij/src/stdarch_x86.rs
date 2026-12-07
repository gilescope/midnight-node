use core::mem;

pub use core::arch::x86_64::*;

pub const fn _MM_SHUFFLE(z: u32, y: u32, x: u32, w: u32) -> i32 {
    ((z << 6) | (y << 4) | (x << 2) | w) as i32
}

pub const fn _mm_set_epi64x(e1: i64, e0: i64) -> __m128i {
    unsafe { mem::transmute([e0, e1]) }
}

pub const fn _mm_set_epi32(e3: i32, e2: i32, e1: i32, e0: i32) -> __m128i {
    unsafe { mem::transmute([e0, e1, e2, e3]) }
}







































pub const fn _mm_set1_epi64x(a: i64) -> __m128i {
    _mm_set_epi64x(a, a)
}

pub const fn _mm_set1_epi32(a: i32) -> __m128i {
    _mm_set_epi32(a, a, a, a)
}




