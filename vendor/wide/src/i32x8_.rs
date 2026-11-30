use super::*;

pick! {
  if #[cfg(target_feature="avx2")] {
    #[derive(Default, Clone, Copy, PartialEq, Eq)]
    #[repr(C, align(32))]
    pub struct i32x8 { pub(crate) avx2: m256i }
  } else {
    #[derive(Default, Clone, Copy, PartialEq, Eq)]
    #[repr(C, align(32))]
    pub struct i32x8 { pub(crate) a : i32x4, pub(crate) b : i32x4}
  }
}

int_uint_consts!(i32, 8, i32x8, 256);

unsafe impl Zeroable for i32x8 {}
unsafe impl Pod for i32x8 {}

impl Add for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn add(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Sub for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn sub(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Mul for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn mul(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl Add<i32> for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn add(self, rhs: i32) -> Self::Output { unreachable!() 

}
}

impl Sub<i32> for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn sub(self, rhs: i32) -> Self::Output { unreachable!() 

}
}

impl Mul<i32> for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn mul(self, rhs: i32) -> Self::Output { unreachable!() 

}
}

impl Add<i32x8> for i32 {
  type Output = i32x8;
  #[inline]
  #[must_use]
  fn add(self, rhs: i32x8) -> Self::Output { unreachable!() 

}
}

impl Sub<i32x8> for i32 {
  type Output = i32x8;
  #[inline]
  #[must_use]
  fn sub(self, rhs: i32x8) -> Self::Output { unreachable!() 

}
}

impl Mul<i32x8> for i32 {
  type Output = i32x8;
  #[inline]
  #[must_use]
  fn mul(self, rhs: i32x8) -> Self::Output { unreachable!() 

}
}

impl BitAnd for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitand(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl BitOr for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitor(self, rhs: Self) -> Self::Output { unreachable!() 









}
}

impl BitXor for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn bitxor(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

macro_rules! impl_shl_t_for_i32x8 {
  ($($shift_type:ty),+ $(,)?) => {
    $(impl Shl<$shift_type> for i32x8 {
      type Output = Self;
      /// Shifts all lanes by the value given.
      #[inline]
      #[must_use]
      fn shl(self, rhs: $shift_type) -> Self::Output {
        pick! {
          if #[cfg(target_feature="avx2")] {
            let shift = cast([rhs as u64, 0]);
            Self { avx2: shl_all_u32_m256i(self.avx2, shift) }
          } else {
            Self {
              a : self.a.shl(rhs),
              b : self.b.shl(rhs),
            }
          }
        }
      }
    })+
  };
}
impl_shl_t_for_i32x8!(i8, u8, i16, u16, i32, u32, i64, u64, i128, u128);

macro_rules! impl_shr_t_for_i32x8 {
  ($($shift_type:ty),+ $(,)?) => {
    $(impl Shr<$shift_type> for i32x8 {
      type Output = Self;
      /// Shifts all lanes by the value given.
      #[inline]
      #[must_use]
      fn shr(self, rhs: $shift_type) -> Self::Output {
        pick! {
          if #[cfg(target_feature="avx2")] {
            let shift = cast([rhs as u64, 0]);
            Self { avx2: shr_all_i32_m256i(self.avx2, shift) }
          } else {
            Self {
              a : self.a.shr(rhs),
              b : self.b.shr(rhs),
            }
          }
        }
      }
    })+
  };
}

impl_shr_t_for_i32x8!(i8, u8, i16, u16, i32, u32, i64, u64, i128, u128);

/// Shifts lanes by the corresponding lane.
///
/// Bitwise shift-right; yields `self >> mask(rhs)`, where mask removes any
/// high-order bits of `rhs` that would cause the shift to exceed the bitwidth
/// of the type. (same as `wrapping_shr`)
impl Shr<i32x8> for i32x8 {
  type Output = Self;

  #[inline]
  #[must_use]
  fn shr(self, rhs: i32x8) -> Self::Output { unreachable!() 












}
}

/// Shifts lanes by the corresponding lane.
///
/// Bitwise shift-left; yields `self << mask(rhs)`, where mask removes any
/// high-order bits of `rhs` that would cause the shift to exceed the bitwidth
/// of the type. (same as `wrapping_shl`)
impl Shl<i32x8> for i32x8 {
  type Output = Self;

  #[inline]
  #[must_use]
  fn shl(self, rhs: i32x8) -> Self::Output { unreachable!() 













}
}

impl CmpEq for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_eq(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpGt for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_gt(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl CmpLt for i32x8 {
  type Output = Self;
  #[inline]
  #[must_use]
  fn cmp_lt(self, rhs: Self) -> Self::Output { unreachable!() 










}
}

impl From<i16x8> for i32x8 {
  #[inline]
  #[must_use]
  fn from(value: i16x8) -> Self { unreachable!() 

}
}

impl i32x8 {
  #[inline]
  #[must_use]
  pub const fn new(array: [i32; 8]) -> Self {
    unsafe { core::mem::transmute(array) }
  }

  /// widens and sign extends to `i32x8`
  #[inline]
  #[must_use]
  pub fn from_i16x8(v: i16x8) -> Self { unreachable!() 





















}

  /// widens and zero extends to `i32x8`
  #[inline]
  #[must_use]
  pub fn from_u16x8(v: u16x8) -> Self { unreachable!() 





















}

  #[inline]
  #[must_use]
  pub fn blend(self, t: Self, f: Self) -> Self { unreachable!() 










}

  /// horizontal add of all the elements of the vector
  #[inline]
  #[must_use]
  pub fn reduce_add(self) -> i32 { unreachable!() 


}

  /// horizontal max of all the elements of the vector
  #[inline]
  #[must_use]
  pub fn reduce_max(self) -> i32 { unreachable!() 


}

  /// horizontal min of all the elements of the vector
  #[inline]
  #[must_use]
  pub fn reduce_min(self) -> i32 { unreachable!() 


}

  #[inline]
  #[must_use]
  pub fn abs(self) -> Self { unreachable!() 










}

  #[inline]
  #[must_use]
  pub fn unsigned_abs(self) -> u32x8 { unreachable!() 










}

  #[inline]
  #[must_use]
  pub fn max(self, rhs: Self) -> Self { unreachable!() 










}
  #[inline]
  #[must_use]
  pub fn min(self, rhs: Self) -> Self { unreachable!() 










}
  #[inline]
  #[must_use]
  pub fn round_float(self) -> f32x8 { unreachable!() 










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

  /// Transpose matrix of 8x8 `i32` matrix. Currently only accelerated on AVX2.
  #[must_use]
  #[inline]
  pub fn transpose(data: [i32x8; 8]) -> [i32x8; 8] { unreachable!() 




































































}

  #[inline]
  pub fn to_array(self) -> [i32; 8] { unreachable!() 

}

  #[inline]
  pub fn as_array_ref(&self) -> &[i32; 8] { unreachable!() 

}

  #[inline]
  pub fn as_array_mut(&mut self) -> &mut [i32; 8] { unreachable!() 

}
}

impl Not for i32x8 {
  type Output = Self;
  #[inline]
  fn not(self) -> Self { unreachable!() 










}
}
