//! Support utilities for crate development.

use core::any::TypeId;

use crate::{
	order::BitOrder,
	store::BitStore,
};

/// Constructs formatting-trait implementations by delegating.
macro_rules! easy_fmt {
	($(impl $fmt:ident)+ for BitArray) => { $(
		impl<A, O> core::fmt::$fmt for $crate::array::BitArray<A, O>
		where
			O: $crate::order::BitOrder,
			A: $crate::view::BitViewSized,
		{
			#[inline]
			#[cfg(not(tarpaulin_include))]
			fn fmt(&self, fmt: &mut core::fmt::Formatter) -> core::fmt::Result {
				core::fmt::$fmt::fmt(self.as_bitslice(), fmt)
			}
		}
	)+ };
	($(impl $fmt:ident)+ for $this:ident) => { $(
		impl<T, O> core::fmt::$fmt for $this<T, O>
		where
			O: $crate::order::BitOrder,
			T: $crate::store::BitStore,
		{
			#[inline]
			#[cfg(not(tarpaulin_include))]
			fn fmt(&self, fmt: &mut core::fmt::Formatter) -> core::fmt::Result {
				core::fmt::$fmt::fmt(self.as_bitslice(), fmt)
			}
		}
	)+ };
}

/// Implements some `Iterator` functions that have boilerplate behavior.
macro_rules! easy_iter {
	() => {
		#[inline]
		fn size_hint(&self) -> (usize, Option<usize>) {
			let len = self.len();
			(len, Some(len))
		}

		#[inline]
		fn count(self) -> usize {
			self.len()
		}

		#[inline]
		fn last(mut self) -> Option<Self::Item> {
			self.next_back()
		}
	};
}





