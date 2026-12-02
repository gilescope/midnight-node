// This file is part of Substrate.

// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Provides a type that wraps another type and provides a default value.

use crate::traits::{Bounded, One, Zero};
use codec::{Compact, CompactAs, Decode, DecodeWithMemTracking, Encode, HasCompact, MaxEncodedLen};
use core::{
	fmt::Display,
	marker::PhantomData,
	ops::{
		Add, AddAssign, BitAnd, BitOr, BitXor, Deref, Div, DivAssign, Mul, MulAssign, Not, Rem,
		RemAssign, Shl, Shr, Sub, SubAssign,
	},
};
use num_traits::{
	CheckedAdd, CheckedDiv, CheckedMul, CheckedNeg, CheckedRem, CheckedShl, CheckedShr, CheckedSub,
	Num, NumCast, PrimInt, Saturating, ToPrimitive,
};
use scale_info::{StaticTypeInfo, TypeInfo};
use sp_core::Get;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A type that wraps another type and provides a default value.
///
/// Passes through arithmetical and many other operations to the inner value.
/// Type information for metadata is the same as the inner value's type.
#[derive(Encode, Decode, DecodeWithMemTracking, Debug, MaxEncodedLen)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TypeWithDefault<T, D: Get<T>>(T, PhantomData<D>);

impl<T, D: Get<T>> TypeWithDefault<T, D> {
	fn new(value: T) -> Self { unreachable!() 

}
}

// Hides implementation details from the outside (for metadata type information).
//
// The type info showed in metadata is the one of the inner value's type.
impl<T: StaticTypeInfo, D: Get<T> + 'static> TypeInfo for TypeWithDefault<T, D> {
	type Identity = Self;

	fn type_info() -> scale_info::Type { unreachable!() 

}
}

impl<T: Clone, D: Get<T>> Clone for TypeWithDefault<T, D> {
	fn clone(&self) -> Self { unreachable!() 

}
}

impl<T: Copy, D: Get<T>> Copy for TypeWithDefault<T, D> {}

impl<T: PartialEq, D: Get<T>> PartialEq for TypeWithDefault<T, D> {
	fn eq(&self, other: &Self) -> bool { unreachable!() 

}
}

impl<T: Eq, D: Get<T>> Eq for TypeWithDefault<T, D> {}

impl<T: PartialOrd, D: Get<T>> PartialOrd for TypeWithDefault<T, D> {
	fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> { unreachable!() 

}
}

impl<T: Ord, D: Get<T>> Ord for TypeWithDefault<T, D> {
	fn cmp(&self, other: &Self) -> core::cmp::Ordering { unreachable!() 

}
}

impl<T, D: Get<T>> Deref for TypeWithDefault<T, D> {
	type Target = T;
	fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl<T, D: Get<T>> Default for TypeWithDefault<T, D> {
	fn default() -> Self { unreachable!() 

}
}

impl<T: CheckedNeg, D: Get<T>> CheckedNeg for TypeWithDefault<T, D> {
	fn checked_neg(&self) -> Option<Self> { unreachable!() 

}
}

impl<T: CheckedRem, D: Get<T>> CheckedRem for TypeWithDefault<T, D> {
	fn checked_rem(&self, rhs: &Self) -> Option<Self> { unreachable!() 

}
}

impl<T: CheckedShr, D: Get<T>> CheckedShr for TypeWithDefault<T, D> {
	fn checked_shr(&self, n: u32) -> Option<Self> { unreachable!() 

}
}

impl<T: CheckedShl, D: Get<T>> CheckedShl for TypeWithDefault<T, D> {
	fn checked_shl(&self, n: u32) -> Option<Self> { unreachable!() 

}
}

impl<T: Rem<Output = T>, D: Get<T>> Rem for TypeWithDefault<T, D> {
	type Output = Self;
	fn rem(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: Rem<u32, Output = T>, D: Get<T>> Rem<u32> for TypeWithDefault<T, D> {
	type Output = Self;
	fn rem(self, rhs: u32) -> Self { unreachable!() 

}
}

impl<T: Shr<u32, Output = T>, D: Get<T>> Shr<u32> for TypeWithDefault<T, D> {
	type Output = Self;
	fn shr(self, rhs: u32) -> Self { unreachable!() 

}
}

impl<T: Shr<usize, Output = T>, D: Get<T>> Shr<usize> for TypeWithDefault<T, D> {
	type Output = Self;
	fn shr(self, rhs: usize) -> Self { unreachable!() 

}
}

impl<T: Shl<u32, Output = T>, D: Get<T>> Shl<u32> for TypeWithDefault<T, D> {
	type Output = Self;
	fn shl(self, rhs: u32) -> Self { unreachable!() 

}
}

impl<T: Shl<usize, Output = T>, D: Get<T>> Shl<usize> for TypeWithDefault<T, D> {
	type Output = Self;
	fn shl(self, rhs: usize) -> Self { unreachable!() 

}
}

impl<T: RemAssign, D: Get<T>> RemAssign for TypeWithDefault<T, D> {
	fn rem_assign(&mut self, rhs: Self) { unreachable!() 

}
}

impl<T: DivAssign, D: Get<T>> DivAssign for TypeWithDefault<T, D> {
	fn div_assign(&mut self, rhs: Self) { unreachable!() 

}
}

impl<T: MulAssign, D: Get<T>> MulAssign for TypeWithDefault<T, D> {
	fn mul_assign(&mut self, rhs: Self) { unreachable!() 

}
}

impl<T: SubAssign, D: Get<T>> SubAssign for TypeWithDefault<T, D> {
	fn sub_assign(&mut self, rhs: Self) { unreachable!() 

}
}

impl<T: AddAssign, D: Get<T>> AddAssign for TypeWithDefault<T, D> {
	fn add_assign(&mut self, rhs: Self) { unreachable!() 

}
}

impl<T: Display, D: Get<T>> Display for TypeWithDefault<T, D> {
	fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 

}
}

macro_rules! impl_from {
    ($for_type:ty $(, $from_type:ty)*) => {
		$(
			impl<D: Get<$for_type>> From<$from_type> for TypeWithDefault<$for_type, D> {
				fn from(value: $from_type) -> Self {
					Self::new(value.into())
				}
			}
		)*
    }
}
impl_from!(u128, u128, u64, u32, u16, u8);
impl_from!(u64, u64, u32, u16, u8);
impl_from!(u32, u32, u16, u8);
impl_from!(u16, u16, u8);
impl_from!(u8, u8);

macro_rules! impl_try_from {
    ($for_type:ty $(, $try_from_type:ty)*) => {
		$(
			impl<D: Get<$for_type>> TryFrom<$try_from_type> for TypeWithDefault<$for_type, D> {
				type Error = <$for_type as TryFrom<$try_from_type>>::Error;
				fn try_from(n: $try_from_type) -> Result<TypeWithDefault<$for_type, D>, Self::Error> {
					<$for_type as TryFrom<$try_from_type>>::try_from(n).map(Self::new)
				}
			}
		)*
    }
}
impl_try_from!(u8, u16, u32, u64, u128);
impl_try_from!(u16, u32, u64, u128);
impl_try_from!(u32, u64, u128);
impl_try_from!(u64, u128);

impl<T: TryFrom<usize>, D: Get<T>> TryFrom<usize> for TypeWithDefault<T, D> {
	type Error = <T as TryFrom<usize>>::Error;
	fn try_from(n: usize) -> Result<TypeWithDefault<T, D>, Self::Error> { unreachable!() 

}
}

impl<T: TryInto<u8>, D: Get<T>> TryFrom<TypeWithDefault<T, D>> for u8 {
	type Error = <T as TryInto<u8>>::Error;
	fn try_from(value: TypeWithDefault<T, D>) -> Result<Self, Self::Error> { unreachable!() 

}
}

impl<T: TryInto<u16>, D: Get<T>> TryFrom<TypeWithDefault<T, D>> for u16 {
	type Error = <T as TryInto<u16>>::Error;
	fn try_from(value: TypeWithDefault<T, D>) -> Result<Self, Self::Error> { unreachable!() 

}
}

impl<T: TryInto<u32>, D: Get<T>> TryFrom<TypeWithDefault<T, D>> for u32 {
	type Error = <T as TryInto<u32>>::Error;
	fn try_from(value: TypeWithDefault<T, D>) -> Result<Self, Self::Error> { unreachable!() 

}
}

impl<T: TryInto<u64>, D: Get<T>> TryFrom<TypeWithDefault<T, D>> for u64 {
	type Error = <T as TryInto<u64>>::Error;
	fn try_from(value: TypeWithDefault<T, D>) -> Result<Self, Self::Error> { unreachable!() 

}
}

impl<T: TryInto<u128>, D: Get<T>> TryFrom<TypeWithDefault<T, D>> for u128 {
	type Error = <T as TryInto<u128>>::Error;
	fn try_from(value: TypeWithDefault<T, D>) -> Result<Self, Self::Error> { unreachable!() 

}
}

impl<T: TryInto<usize>, D: Get<T>> TryFrom<TypeWithDefault<T, D>> for usize {
	type Error = <T as TryInto<usize>>::Error;
	fn try_from(value: TypeWithDefault<T, D>) -> Result<Self, Self::Error> { unreachable!() 

}
}

impl<T: Zero + PartialEq, D: Get<T>> Zero for TypeWithDefault<T, D> {
	fn zero() -> Self { unreachable!() 

}

	fn is_zero(&self) -> bool { unreachable!() 

}
}

impl<T: Bounded, D: Get<T>> Bounded for TypeWithDefault<T, D> {
	fn min_value() -> Self { unreachable!() 

}

	fn max_value() -> Self { unreachable!() 

}
}

impl<T: PrimInt, D: Get<T>> PrimInt for TypeWithDefault<T, D> {
	fn count_ones(self) -> u32 { unreachable!() 

}

	fn leading_zeros(self) -> u32 { unreachable!() 

}

	fn trailing_zeros(self) -> u32 { unreachable!() 

}

	fn rotate_left(self, n: u32) -> Self { unreachable!() 

}

	fn rotate_right(self, n: u32) -> Self { unreachable!() 

}

	fn swap_bytes(self) -> Self { unreachable!() 

}

	fn from_be(x: Self) -> Self { unreachable!() 

}

	fn from_le(x: Self) -> Self { unreachable!() 

}

	fn to_be(self) -> Self { unreachable!() 

}

	fn to_le(self) -> Self { unreachable!() 

}

	fn count_zeros(self) -> u32 { unreachable!() 

}

	fn signed_shl(self, n: u32) -> Self { unreachable!() 

}

	fn signed_shr(self, n: u32) -> Self { unreachable!() 

}

	fn unsigned_shl(self, n: u32) -> Self { unreachable!() 

}

	fn unsigned_shr(self, n: u32) -> Self { unreachable!() 

}

	fn pow(self, exp: u32) -> Self { unreachable!() 

}
}

impl<T: Saturating, D: Get<T>> Saturating for TypeWithDefault<T, D> {
	fn saturating_add(self, rhs: Self) -> Self { unreachable!() 

}

	fn saturating_sub(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: Div<Output = T>, D: Get<T>> Div for TypeWithDefault<T, D> {
	type Output = Self;
	fn div(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: Mul<Output = T>, D: Get<T>> Mul for TypeWithDefault<T, D> {
	type Output = Self;
	fn mul(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: CheckedDiv, D: Get<T>> CheckedDiv for TypeWithDefault<T, D> {
	fn checked_div(&self, rhs: &Self) -> Option<Self> { unreachable!() 

}
}

impl<T: CheckedMul, D: Get<T>> CheckedMul for TypeWithDefault<T, D> {
	fn checked_mul(&self, rhs: &Self) -> Option<Self> { unreachable!() 

}
}

impl<T: Sub<Output = T>, D: Get<T>> Sub for TypeWithDefault<T, D> {
	type Output = Self;
	fn sub(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: CheckedSub, D: Get<T>> CheckedSub for TypeWithDefault<T, D> {
	fn checked_sub(&self, rhs: &Self) -> Option<Self> { unreachable!() 

}
}

impl<T: Add<Output = T>, D: Get<T>> Add for TypeWithDefault<T, D> {
	type Output = Self;
	fn add(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: CheckedAdd, D: Get<T>> CheckedAdd for TypeWithDefault<T, D> {
	fn checked_add(&self, rhs: &Self) -> Option<Self> { unreachable!() 

}
}

impl<T: BitAnd<Output = T>, D: Get<T>> BitAnd for TypeWithDefault<T, D> {
	type Output = Self;
	fn bitand(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: BitOr<Output = T>, D: Get<T>> BitOr for TypeWithDefault<T, D> {
	type Output = Self;
	fn bitor(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: BitXor<Output = T>, D: Get<T>> BitXor for TypeWithDefault<T, D> {
	type Output = Self;
	fn bitxor(self, rhs: Self) -> Self { unreachable!() 

}
}

impl<T: One, D: Get<T>> One for TypeWithDefault<T, D> {
	fn one() -> Self { unreachable!() 

}
}

impl<T: Not<Output = T>, D: Get<T>> Not for TypeWithDefault<T, D> {
	type Output = Self;
	fn not(self) -> Self { unreachable!() 

}
}

impl<T: NumCast, D: Get<T>> NumCast for TypeWithDefault<T, D> {
	fn from<P: ToPrimitive>(n: P) -> Option<Self> { unreachable!() 

}
}

impl<T: Num, D: Get<T>> Num for TypeWithDefault<T, D> {
	type FromStrRadixErr = <T as Num>::FromStrRadixErr;

	fn from_str_radix(s: &str, radix: u32) -> Result<Self, Self::FromStrRadixErr> { unreachable!() 

}
}

impl<T: ToPrimitive, D: Get<T>> ToPrimitive for TypeWithDefault<T, D> {
	fn to_i64(&self) -> Option<i64> { unreachable!() 

}

	fn to_u64(&self) -> Option<u64> { unreachable!() 

}

	fn to_i128(&self) -> Option<i128> { unreachable!() 

}

	fn to_u128(&self) -> Option<u128> { unreachable!() 

}
}

impl<T, D: Get<T>> From<Compact<TypeWithDefault<T, D>>> for TypeWithDefault<T, D> {
	fn from(c: Compact<TypeWithDefault<T, D>>) -> Self { unreachable!() 

}
}

impl<T: HasCompact, D: Get<T>> CompactAs for TypeWithDefault<T, D> {
	type As = T;

	fn encode_as(&self) -> &Self::As { unreachable!() 

}

	fn decode_from(val: Self::As) -> Result<Self, codec::Error> { unreachable!() 

}
}

#[cfg(test)]
mod tests {
	use super::TypeWithDefault;
	use scale_info::TypeInfo;
	use sp_arithmetic::traits::{AtLeast16Bit, AtLeast32Bit, AtLeast8Bit};
	use sp_core::Get;

	#[test]
	#[allow(dead_code)]
	fn test_type_with_default_impl_base_arithmetic() {
		trait WrapAtLeast8Bit: AtLeast8Bit {}
		trait WrapAtLeast16Bit: AtLeast16Bit {}
		trait WrapAtLeast32Bit: AtLeast32Bit {}

		struct Getu8;
		impl Get<u8> for Getu8 {
			fn get() -> u8 {
				0
			}
		}
		type U8WithDefault = TypeWithDefault<u8, Getu8>;
		impl WrapAtLeast8Bit for U8WithDefault {}

		struct Getu16;
		impl Get<u16> for Getu16 {
			fn get() -> u16 {
				0
			}
		}
		type U16WithDefault = TypeWithDefault<u16, Getu16>;
		impl WrapAtLeast16Bit for U16WithDefault {}

		struct Getu32;
		impl Get<u32> for Getu32 {
			fn get() -> u32 {
				0
			}
		}
		type U32WithDefault = TypeWithDefault<u32, Getu32>;
		impl WrapAtLeast32Bit for U32WithDefault {}

		struct Getu64;
		impl Get<u64> for Getu64 {
			fn get() -> u64 {
				0
			}
		}
		type U64WithDefault = TypeWithDefault<u64, Getu64>;
		impl WrapAtLeast32Bit for U64WithDefault {}

		struct Getu128;
		impl Get<u128> for Getu128 {
			fn get() -> u128 {
				0
			}
		}
		type U128WithDefault = TypeWithDefault<u128, Getu128>;
		impl WrapAtLeast32Bit for U128WithDefault {}

		assert_eq!(U8WithDefault::type_info(), <u8 as TypeInfo>::type_info());
		assert_eq!(U16WithDefault::type_info(), <u16 as TypeInfo>::type_info());
		assert_eq!(U32WithDefault::type_info(), <u32 as TypeInfo>::type_info());
		assert_eq!(U64WithDefault::type_info(), <u64 as TypeInfo>::type_info());
		assert_eq!(U128WithDefault::type_info(), <u128 as TypeInfo>::type_info());
	}
}
