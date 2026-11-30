use super::*;

pick! {
  if #[cfg(target_feature="avx")] {
    #[derive(Default, Clone, Copy, PartialEq)]
    #[repr(C, align(32))]
    pub struct f32x8 { avx: m256 }
  } else {
    #[derive(Default, Clone, Copy, PartialEq)]
    #[repr(C, align(32))]
    pub struct f32x8 { a : f32x4, b : f32x4 }
  }
}

macro_rules! const_f32_as_f32x8 {
  ($i:ident, $f:expr) => {
    #[allow(non_upper_case_globals)]
    pub const $i: f32x8 = f32x8::new([$f; 8]);
  };
}

impl f32x8 {
  const_f32_as_f32x8!(ONE, 1.0);
  const_f32_as_f32x8!(HALF, 0.5);
  const_f32_as_f32x8!(ZERO, 0.0);
  const_f32_as_f32x8!(E, core::f32::consts::E);
  const_f32_as_f32x8!(FRAC_1_PI, core::f32::consts::FRAC_1_PI);
  const_f32_as_f32x8!(FRAC_2_PI, core::f32::consts::FRAC_2_PI);
  const_f32_as_f32x8!(FRAC_2_SQRT_PI, core::f32::consts::FRAC_2_SQRT_PI);
  const_f32_as_f32x8!(FRAC_1_SQRT_2, core::f32::consts::FRAC_1_SQRT_2);
  const_f32_as_f32x8!(FRAC_PI_2, core::f32::consts::FRAC_PI_2);
  const_f32_as_f32x8!(FRAC_PI_3, core::f32::consts::FRAC_PI_3);
  const_f32_as_f32x8!(FRAC_PI_4, core::f32::consts::FRAC_PI_4);
  const_f32_as_f32x8!(FRAC_PI_6, core::f32::consts::FRAC_PI_6);
  const_f32_as_f32x8!(FRAC_PI_8, core::f32::consts::FRAC_PI_8);
  const_f32_as_f32x8!(LN_2, core::f32::consts::LN_2);
  const_f32_as_f32x8!(LN_10, core::f32::consts::LN_10);
  const_f32_as_f32x8!(LOG2_E, core::f32::consts::LOG2_E);
  const_f32_as_f32x8!(LOG10_E, core::f32::consts::LOG10_E);
  const_f32_as_f32x8!(LOG10_2, core::f32::consts::LOG10_2);
  const_f32_as_f32x8!(LOG2_10, core::f32::consts::LOG2_10);
  const_f32_as_f32x8!(PI, core::f32::consts::PI);
  const_f32_as_f32x8!(SQRT_2, core::f32::consts::SQRT_2);
  const_f32_as_f32x8!(TAU, core::f32::consts::TAU);
}

unsafe impl Zeroable for f32x8 {}
unsafe impl Pod for f32x8 {}

impl Add for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn add(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Sub for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn sub(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Mul for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn mul(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Div for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn div(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Add<f32> for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn add(self, rhs: f32) -> Self::Output { unreachable!() 

}
}

impl Sub<f32> for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn sub(self, rhs: f32) -> Self::Output { unreachable!() 

}
}

impl Mul<f32> for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn mul(self, rhs: f32) -> Self::Output { unreachable!() 

}
}

impl Div<f32> for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn div(self, rhs: f32) -> Self::Output { unreachable!() 

}
}

impl Add<f32x8> for f32 {
  type Output = f32x8;
  #[inline]
  #[must_use]
  fn add(self, rhs: f32x8) -> Self::Output { unreachable!() 

}
}

impl Sub<f32x8> for f32 {
  type Output = f32x8;
  #[inline]
  #[must_use]
  fn sub(self, rhs: f32x8) -> Self::Output { unreachable!() 

}
}

impl Mul<f32x8> for f32 {
  type Output = f32x8;
  #[inline]
  #[must_use]
  fn mul(self, rhs: f32x8) -> Self::Output { unreachable!() 

}
}

impl Div<f32x8> for f32 {
  type Output = f32x8;
  #[inline]
  #[must_use]
  fn div(self, rhs: f32x8) -> Self::Output { unreachable!() 

}
}

impl BitAnd for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitand(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl BitOr for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitor(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl BitXor for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitxor(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpEq for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_eq(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpGe for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_ge(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpGt for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_gt(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpNe for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_ne(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpLe for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_le(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpLt for f32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_lt(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl f32x8 {
  #[inline]
  #[must_use]
  pub const fn new(array: [f32; 8]) -> Self {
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

  /// Calculates the lanewise maximum of both vectors. This doesn't match
  /// IEEE-754 and instead is defined as `self < rhs ? rhs : self`.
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

  /// Rounds each lane into an integer. This is a faster implementation than
  /// `round_int`, but it doesn't handle out of range values or NaNs. For those
  /// values you get implementation defined behavior.
  #[inline]
  #[must_use]
  pub fn fast_round_int(self) -> i32x8 { unreachable!() 









}

  /// Rounds each lane into an integer. This saturates out of range values and
  /// turns NaNs into 0. Use `fast_round_int` for a faster implementation that
  /// doesn't handle out of range values or NaNs.
  #[inline]
  #[must_use]
  pub fn round_int(self) -> i32x8 { unreachable!() 















}

  /// Truncates each lane into an integer. This is a faster implementation than
  /// `trunc_int`, but it doesn't handle out of range values or NaNs. For those
  /// values you get implementation defined behavior.
  #[inline]
  #[must_use]
  pub fn fast_trunc_int(self) -> i32x8 { unreachable!() 










}

  /// Truncates each lane into an integer. This saturates out of range values
  /// and turns NaNs into 0. Use `fast_trunc_int` for a faster implementation
  /// that doesn't handle out of range values or NaNs.
  #[inline]
  #[must_use]
  pub fn trunc_int(self) -> i32x8 { unreachable!() 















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
  #[must_use]
  pub fn asin(self) -> Self { unreachable!() 






























}

  #[inline]
  #[must_use]
  pub fn acos(self) -> Self { unreachable!() 






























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
  pub fn recip(self) -> Self { unreachable!() 










}
  #[inline]
  #[must_use]
  pub fn recip_sqrt(self) -> Self { unreachable!() 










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

  /// Calculate the exponent of a packed `f32x8`
  #[inline]
  #[must_use]
  pub fn exp(self) -> Self { unreachable!() 





















}

  #[inline]
  fn exponent(self) -> f32x8 { unreachable!() 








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
  pub fn sign_bit(self) -> Self { unreachable!() 



}

  /// horizontal add of all the elements of the vector
  #[inline]
  #[must_use]
  pub fn reduce_add(self) -> f32 { unreachable!() 

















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
  pub fn pow_f32x8(self, y: Self) -> Self { unreachable!() 







































































































}
  #[inline]
  pub fn powf(self, y: f32) -> Self { unreachable!() 

}

  /// Transpose matrix of 8x8 `f32` matrix. Currently only accelerated on AVX.
  #[must_use]
  #[inline]
  pub fn transpose(data: [f32x8; 8]) -> [f32x8; 8] { unreachable!() 




































































}

  #[inline]
  pub fn to_array(self) -> [f32; 8] { unreachable!() 

}

  #[inline]
  pub fn as_array_ref(&self) -> &[f32; 8] { unreachable!() 

}

  #[inline]
  pub fn as_array_mut(&mut self) -> &mut [f32; 8] { unreachable!() 

}

  #[inline]
  pub fn from_i32x8(v: i32x8) -> Self { unreachable!() 
















}
}

impl Not for f32x8 {
  type Output = Self;
  #[inline]
  fn not(self) -> Self { unreachable!() 










}
}
