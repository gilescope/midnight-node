use super::*;

pick! {
  if #[cfg(target_feature="avx")] {
    #[derive(Default, Clone, Copy, PartialEq)]
    #[repr(C, align(32))]
    pub struct f64x4 { pub(crate) avx: m256d }
  } else {
    #[derive(Default, Clone, Copy, PartialEq)]
    #[repr(C, align(32))]
    pub struct f64x4 { pub(crate) a: f64x2, pub(crate) b: f64x2 }
  }
}

macro_rules! const_f64_as_f64x4 {
  ($i:ident, $f:expr) => {
    #[allow(non_upper_case_globals)]
    pub const $i: f64x4 = f64x4::new([$f; 4]);
  };
}

impl f64x4 {
  const_f64_as_f64x4!(ONE, 1.0);
  const_f64_as_f64x4!(ZERO, 0.0);
  const_f64_as_f64x4!(HALF, 0.5);
  const_f64_as_f64x4!(E, core::f64::consts::E);
  const_f64_as_f64x4!(FRAC_1_PI, core::f64::consts::FRAC_1_PI);
  const_f64_as_f64x4!(FRAC_2_PI, core::f64::consts::FRAC_2_PI);
  const_f64_as_f64x4!(FRAC_2_SQRT_PI, core::f64::consts::FRAC_2_SQRT_PI);
  const_f64_as_f64x4!(FRAC_1_SQRT_2, core::f64::consts::FRAC_1_SQRT_2);
  const_f64_as_f64x4!(FRAC_PI_2, core::f64::consts::FRAC_PI_2);
  const_f64_as_f64x4!(FRAC_PI_3, core::f64::consts::FRAC_PI_3);
  const_f64_as_f64x4!(FRAC_PI_4, core::f64::consts::FRAC_PI_4);
  const_f64_as_f64x4!(FRAC_PI_6, core::f64::consts::FRAC_PI_6);
  const_f64_as_f64x4!(FRAC_PI_8, core::f64::consts::FRAC_PI_8);
  const_f64_as_f64x4!(LN_2, core::f64::consts::LN_2);
  const_f64_as_f64x4!(LN_10, core::f64::consts::LN_10);
  const_f64_as_f64x4!(LOG2_E, core::f64::consts::LOG2_E);
  const_f64_as_f64x4!(LOG10_E, core::f64::consts::LOG10_E);
  const_f64_as_f64x4!(LOG10_2, core::f64::consts::LOG10_2);
  const_f64_as_f64x4!(LOG2_10, core::f64::consts::LOG2_10);
  const_f64_as_f64x4!(PI, core::f64::consts::PI);
  const_f64_as_f64x4!(SQRT_2, core::f64::consts::SQRT_2);
  const_f64_as_f64x4!(TAU, core::f64::consts::TAU);
}

unsafe impl Zeroable for f64x4 {}
unsafe impl Pod for f64x4 {}

impl Add for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn add(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Sub for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn sub(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Mul for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn mul(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Div for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn div(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Add<f64> for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn add(self, rhs: f64) -> Self::Output { unreachable!() 

}
}

impl Sub<f64> for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn sub(self, rhs: f64) -> Self::Output { unreachable!() 

}
}

impl Mul<f64> for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn mul(self, rhs: f64) -> Self::Output { unreachable!() 

}
}

impl Div<f64> for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn div(self, rhs: f64) -> Self::Output { unreachable!() 

}
}

impl Add<f64x4> for f64 {
  type Output = f64x4;
  #[inline]
  #[must_use]
  fn add(self, rhs: f64x4) -> Self::Output { unreachable!() 

}
}

impl Sub<f64x4> for f64 {
  type Output = f64x4;
  #[inline]
  #[must_use]
  fn sub(self, rhs: f64x4) -> Self::Output { unreachable!() 

}
}

impl Mul<f64x4> for f64 {
  type Output = f64x4;
  #[inline]
  #[must_use]
  fn mul(self, rhs: f64x4) -> Self::Output { unreachable!() 

}
}

impl Div<f64x4> for f64 {
  type Output = f64x4;
  #[inline]
  #[must_use]
  fn div(self, rhs: f64x4) -> Self::Output { unreachable!() 

}
}

impl BitAnd for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitand(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl BitOr for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitor(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl BitXor for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitxor(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpEq for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_eq(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpGe for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_ge(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpGt for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_gt(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpNe for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_ne(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpLe for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_le(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpLt for f64x4 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_lt(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl f64x4 {
  #[inline]
  #[must_use]
  pub const fn new(array: [f64; 4]) -> Self {
    unsafe { core::mem::transmute(array) }
  }
  #[inline]
  #[must_use]
  pub fn blend(self, t: Self, f: Self) -> Self { unreachable!() 










}

  #[inline]
  #[must_use]
  pub fn abs(self) -> Self { unreachable!() 











}

  #[inline]
  #[must_use]
  pub fn floor(self) -> Self { unreachable!() 










}
  #[inline]
  #[must_use]
  pub fn ceil(self) -> Self { unreachable!() 










}

  /// Calculates the lanewise maximum of both vectors. This is a faster
  /// implementation than `max`, but it doesn't specify any behavior if NaNs are
  /// involved.
  #[inline]
  #[must_use]
  pub fn fast_max(self, rhs: Self) -> Self { unreachable!() 










}

  /// Calculates the lanewise maximum of both vectors. If either lane is NaN,
  /// the other lane gets chosen. Use `fast_max` for a faster implementation
  /// that doesn't handle NaNs.
  #[inline]
  #[must_use]
  pub fn max(self, rhs: Self) -> Self { unreachable!() 













}

  /// Calculates the lanewise minimum of both vectors. This is a faster
  /// implementation than `min`, but it doesn't specify any behavior if NaNs are
  /// involved.
  #[inline]
  #[must_use]
  pub fn fast_min(self, rhs: Self) -> Self { unreachable!() 










}

  /// Calculates the lanewise minimum of both vectors. If either lane is NaN,
  /// the other lane gets chosen. Use `fast_min` for a faster implementation
  /// that doesn't handle NaNs.
  #[inline]
  #[must_use]
  pub fn min(self, rhs: Self) -> Self { unreachable!() 













}

  #[inline]
  #[must_use]
  pub fn is_nan(self) -> Self { unreachable!() 










}

  #[inline]
  #[must_use]
  pub fn is_finite(self) -> Self { unreachable!() 





}

  #[inline]
  #[must_use]
  pub fn is_inf(self) -> Self { unreachable!() 





}

  #[inline]
  #[must_use]
  pub fn round(self) -> Self { unreachable!() 










}

  #[inline]
  #[must_use]
  pub fn round_int(self) -> i64x4 { unreachable!() 








}

  #[inline]
  #[must_use]
  pub fn mul_add(self, m: Self, a: Self) -> Self { unreachable!() 













}

  #[inline]
  #[must_use]
  pub fn mul_sub(self, m: Self, a: Self) -> Self { unreachable!() 













}

  #[inline]
  #[must_use]
  pub fn mul_neg_add(self, m: Self, a: Self) -> Self { unreachable!() 













}

  #[inline]
  #[must_use]
  pub fn mul_neg_sub(self, m: Self, a: Self) -> Self { unreachable!() 













}

  #[inline]
  #[must_use]
  pub fn flip_signs(self, signs: Self) -> Self { unreachable!() 

}

  #[inline]
  #[must_use]
  pub fn copysign(self, sign: Self) -> Self { unreachable!() 


}

  #[inline]
  pub fn asin_acos(self) -> (Self, Self) { unreachable!() 
























































































}

  #[inline]
  pub fn acos(self) -> Self { unreachable!() 


















































































}
  #[inline]
  #[must_use]
  pub fn asin(self) -> Self { unreachable!() 


















































































}

  #[inline]
  pub fn atan(self) -> Self { unreachable!() 




















































}

  #[inline]
  pub fn atan2(self, x: Self) -> Self { unreachable!() 












































































}

  #[inline]
  #[must_use]
  pub fn sin_cos(self) -> (Self, Self) { unreachable!() 























































}
  #[inline]
  #[must_use]
  pub fn sin(self) -> Self { unreachable!() 


}
  #[inline]
  #[must_use]
  pub fn cos(self) -> Self { unreachable!() 


}
  #[inline]
  #[must_use]
  pub fn tan(self) -> Self { unreachable!() 


}
  #[inline]
  #[must_use]
  pub fn to_degrees(self) -> Self { unreachable!() 


}
  #[inline]
  #[must_use]
  pub fn to_radians(self) -> Self { unreachable!() 


}
  #[inline]
  #[must_use]
  pub fn sqrt(self) -> Self { unreachable!() 










}
  #[inline]
  #[must_use]
  pub fn move_mask(self) -> i32 { unreachable!() 







}
  #[inline]
  #[must_use]
  pub fn any(self) -> bool { unreachable!() 







}
  #[inline]
  #[must_use]
  pub fn all(self) -> bool { unreachable!() 







}
  #[inline]
  #[must_use]
  pub fn none(self) -> bool { unreachable!() 

}

  #[inline]
  fn vm_pow2n(self) -> Self { unreachable!() 





}

  /// Calculate the exponent of a packed `f64x4`
  #[inline]
  #[must_use]
  pub fn exp(self) -> Self { unreachable!() 


























}

  #[inline]
  fn exponent(self) -> f64x4 { unreachable!() 








}

  #[inline]
  fn fraction_2(self) -> Self { unreachable!() 





}
  #[inline]
  fn is_zero_or_subnormal(self) -> Self { unreachable!() 



}
  #[inline]
  fn infinity() -> Self { unreachable!() 

}
  #[inline]
  fn nan_log() -> Self { unreachable!() 

}
  #[inline]
  fn nan_pow() -> Self { unreachable!() 

}
  #[inline]
  fn sign_bit(self) -> Self { unreachable!() 



}

  /// horizontal add of all the elements of the vector
  #[inline]
  pub fn reduce_add(self) -> f64 { unreachable!() 













}

  /// Natural log (ln(x))
  #[inline]
  #[must_use]
  pub fn ln(self) -> Self { unreachable!() 













































}

  #[inline]
  #[must_use]
  pub fn log2(self) -> Self { unreachable!() 

}
  #[inline]
  #[must_use]
  pub fn log10(self) -> Self { unreachable!() 

}

  #[inline]
  #[must_use]
  pub fn pow_f64x4(self, y: Self) -> Self { unreachable!() 


















































































































}
  #[inline]
  pub fn powf(self, y: f64) -> Self { unreachable!() 

}

  #[inline]
  pub fn to_array(self) -> [f64; 4] { unreachable!() 

}

  #[inline]
  pub fn as_array_ref(&self) -> &[f64; 4] { unreachable!() 

}

  #[inline]
  pub fn as_array_mut(&mut self) -> &mut [f64; 4] { unreachable!() 

}

  #[inline]
  pub fn from_i32x4(v: i32x4) -> Self { unreachable!() 












}
}

impl From<i32x4> for f64x4 {
  #[inline]
  fn from(v: i32x4) -> Self { unreachable!() 

}
}

impl Not for f64x4 {
  type Output = Self;
  #[inline]
  fn not(self) -> Self { unreachable!() 










}
}
