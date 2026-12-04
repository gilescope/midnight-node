#![doc = include_str!("../../doc/slice/api.md")]

use core::{
	cmp,
	ops::{
		Range,
		RangeFrom,
		RangeFull,
		RangeInclusive,
		RangeTo,
		RangeToInclusive,
	},
};

use wyz::{
	comu::{
		Const,
		Mut,
	},
	range::RangeExt,
};

use super::{
	BitSlice,
	Chunks,
	ChunksExact,
	ChunksExactMut,
	ChunksMut,
	Iter,
	IterMut,
	RChunks,
	RChunksExact,
	RChunksExactMut,
	RChunksMut,
	RSplit,
	RSplitMut,
	RSplitN,
	RSplitNMut,
	Split,
	SplitInclusive,
	SplitInclusiveMut,
	SplitMut,
	SplitN,
	SplitNMut,
	Windows,
};
#[cfg(feature = "alloc")]
use crate::vec::BitVec;
use crate::{
	array::BitArray,
	domain::Domain,
	mem::{
		self,
		BitRegister,
	},
	order::BitOrder,
	ptr::{
		BitPtr,
		BitRef,
		BitSpan,
		BitSpanError,
	},
	store::BitStore,
};

/// Port of the `[T]` inherent API.
impl<T, O> BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{
	/// Gets the number of bits in the bit-slice.
	///
	/// ## Original
	///
	/// [`slice::len`](https://doc.rust-lang.org/std/primitive.slice.html#method.len)
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// assert_eq!(bits![].len(), 0);
	/// assert_eq!(bits![0; 10].len(), 10);
	/// ```
	#[inline]
	pub fn len(&self) -> usize { unreachable!() 

}

	/// Tests if the bit-slice is empty (length zero).
	///
	/// ## Original
	///
	/// [`slice::is_empty`](https://doc.rust-lang.org/std/primitive.slice.html#method.is_empty)
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// assert!(bits![].is_empty());
	/// assert!(!bits![0; 10].is_empty());
	/// ```
	#[inline]
	pub fn is_empty(&self) -> bool { unreachable!() 

}









	/// Gets a reference to a single bit or a subsection of the bit-slice,
	/// depending on the type of `index`.
	///
	/// - If given a `usize`, this produces a reference structure to the `bool`
	///   at the position.
	/// - If given any form of range, this produces a smaller bit-slice.
	///
	/// This returns `None` if the `index` departs the bounds of `self`.
	///
	/// ## Original
	///
	/// [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get)
	///
	/// ## API Differences
	///
	/// `BitSliceIndex` uses discrete types for immutable and mutable
	/// references, rather than a single referent type.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bits![0, 1, 0];
	/// assert_eq!(bits.get(1).as_deref(), Some(&true));
	/// assert_eq!(bits.get(0 .. 2), Some(bits![0, 1]));
	/// assert!(bits.get(3).is_none());
	/// assert!(bits.get(0 .. 4).is_none());
	/// ```
	#[inline]
	pub fn get<'a, I>(&'a self, index: I) -> Option<I::Immut>
	where I: BitSliceIndex<'a, T, O> { unreachable!() 

}

	/// Gets a mutable reference to a single bit or a subsection of the
	/// bit-slice, depending on the type of `index`.
	///
	/// - If given a `usize`, this produces a reference structure to the `bool`
	///   at the position.
	/// - If given any form of range, this produces a smaller bit-slice.
	///
	/// This returns `None` if the `index` departs the bounds of `self`.
	///
	/// ## Original
	///
	/// [`slice::get_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_mut)
	///
	/// ## API Differences
	///
	/// `BitSliceIndex` uses discrete types for immutable and mutable
	/// references, rather than a single referent type.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bits![mut 0; 3];
	///
	/// *bits.get_mut(0).unwrap() = true;
	/// bits.get_mut(1 ..).unwrap().fill(true);
	/// assert_eq!(bits, bits![1; 3]);
	/// ```
	#[inline]
	pub fn get_mut<'a, I>(&'a mut self, index: I) -> Option<I::Mut>
	where I: BitSliceIndex<'a, T, O> { unreachable!() 

}

	/// Gets a reference to a single bit or to a subsection of the bit-slice,
	/// without bounds checking.
	///
	/// This has the same arguments and behavior as [`.get()`], except that it
	/// does not check that `index` is in bounds.
	///
	/// ## Original
	///
	/// [`slice::get_unchecked`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_unchecked)
	///
	/// ## Safety
	///
	/// You must ensure that `index` is within bounds (within the range `0 ..
	/// self.len()`), or this method will introduce memory safety and/or
	/// undefined behavior.
	///
	/// It is library-level undefined behavior to index beyond the length of any
	/// bit-slice, even if you **know** that the offset remains within an
	/// allocation as measured by Rust or LLVM.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let data = 0b0001_0010u8;
	/// let bits = &data.view_bits::<Lsb0>()[.. 3];
	///
	/// unsafe {
	///   assert!(bits.get_unchecked(1));
	///   assert!(bits.get_unchecked(4));
	/// }
	/// ```
	///
	/// [`.get()`]: Self::get
	#[inline]
	pub unsafe fn get_unchecked<'a, I>(&'a self, index: I) -> I::Immut
	where I: BitSliceIndex<'a, T, O> { unreachable!() 

}

	/// Gets a mutable reference to a single bit or a subsection of the
	/// bit-slice, depending on the type of `index`.
	///
	/// This has the same arguments and behavior as [`.get_mut()`], except that
	/// it does not check that `index` is in bounds.
	///
	/// ## Original
	///
	/// [`slice::get_unchecked_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_unchecked_mut)
	///
	/// ## Safety
	///
	/// You must ensure that `index` is within bounds (within the range `0 ..
	/// self.len()`), or this method will introduce memory safety and/or
	/// undefined behavior.
	///
	/// It is library-level undefined behavior to index beyond the length of any
	/// bit-slice, even if you **know** that the offset remains within an
	/// allocation as measured by Rust or LLVM.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let mut data = 0u8;
	/// let bits = &mut data.view_bits_mut::<Lsb0>()[.. 3];
	///
	/// unsafe {
	///   bits.get_unchecked_mut(1).commit(true);
	///   bits.get_unchecked_mut(4 .. 6).fill(true);
	/// }
	/// assert_eq!(data, 0b0011_0010);
	/// ```
	///
	/// [`.get_mut()`]: Self::get_mut
	#[inline]
	pub unsafe fn get_unchecked_mut<'a, I>(&'a mut self, index: I) -> I::Mut
	where I: BitSliceIndex<'a, T, O> { unreachable!() 

}

	#[inline]
	#[cfg(not(tarpaulin_include))]
	#[deprecated = "use `.as_bitptr()` instead"]
	#[allow(missing_docs, clippy::missing_docs_in_private_items)]
	pub fn as_ptr(&self) -> BitPtr<Const, T, O> { unreachable!() 

}

	#[inline]
	#[cfg(not(tarpaulin_include))]
	#[deprecated = "use `.as_mut_bitptr()` instead"]
	#[allow(missing_docs, clippy::missing_docs_in_private_items)]
	pub fn as_mut_ptr(&mut self) -> BitPtr<Mut, T, O> { unreachable!() 

}

	/// Produces a range of bit-pointers to each bit in the bit-slice.
	///
	/// This is a standard-library range, which has no real functionality for
	/// pointer types. You should prefer [`.as_bitptr_range()`] instead, as it
	/// produces a custom structure that provides expected ranging
	/// functionality.
	///
	/// ## Original
	///
	/// [`slice::as_ptr_range`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_ptr_range)
	///
	/// [`.as_bitptr_range()`]: Self::as_bitptr_range
	#[inline]
	#[cfg(not(tarpaulin_include))]
	pub fn as_ptr_range(&self) -> Range<BitPtr<Const, T, O>> { unreachable!() 

}

	/// Produces a range of mutable bit-pointers to each bit in the bit-slice.
	///
	/// This is a standard-library range, which has no real functionality for
	/// pointer types. You should prefer [`.as_mut_bitptr_range()`] instead, as
	/// it produces a custom structure that provides expected ranging
	/// functionality.
	///
	/// ## Original
	///
	/// [`slice::as_mut_ptr_range`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_mut_ptr_range)
	///
	/// [`.as_mut_bitptr_range()`]: Self::as_mut_bitptr_range
	#[inline]
	#[cfg(not(tarpaulin_include))]
	pub fn as_mut_ptr_range(&mut self) -> Range<BitPtr<Mut, T, O>> { unreachable!() 

}



	/// Produces an iterator over each bit in the bit-slice.
	///
	/// ## Original
	///
	/// [`slice::iter`](https://doc.rust-lang.org/std/primitive.slice.html#method.iter)
	///
	/// ## API Differences
	///
	/// This iterator yields proxy-reference structures, not `&bool`. It can be
	/// adapted to yield `&bool` with the [`.by_refs()`] method, or `bool` with
	/// [`.by_vals()`].
	///
	/// This iterator, and its adapters, are fast. Do not try to be more clever
	/// than them by abusing `.as_bitptr_range()`.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bits![0, 1, 0, 1];
	/// let mut iter = bits.iter();
	///
	/// assert!(!iter.next().unwrap());
	/// assert!( iter.next().unwrap());
	/// assert!( iter.next_back().unwrap());
	/// assert!(!iter.next_back().unwrap());
	/// assert!( iter.next().is_none());
	/// ```
	///
	/// [`.by_refs()`]: crate::slice::Iter::by_refs
	/// [`.by_vals()`]: crate::slice::Iter::by_vals
	#[inline]
	pub fn iter(&self) -> Iter<T, O> { unreachable!() 

}







	/// Iterates over non-overlapping subslices of a bit-slice, from the back
	/// edge.
	///
	/// Unlike `.chunks()`, this aligns its chunks to the back edge of `self`.
	/// If `self.len()` is not an even multiple of `chunk_size`, then the
	/// leftover partial chunk is `self[0 .. len % chunk_size]`.
	///
	/// ## Original
	///
	/// [`slice::rchunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.rchunks)
	///
	/// ## Sibling Methods
	///
	/// - [`.rchunks_mut()`] has the same division logic, but each yielded
	///   bit-slice is mutable.
	/// - [`.rchunks_exact()`] does not yield the final chunk if it is shorter
	///   than `chunk_size`.
	/// - [`.chunks()`] iterates from the front of the bit-slice to the back,
	///   with the final, possibly-shorter, segment at the back edge.
	///
	/// ## Panics
	///
	/// This panics if `chunk_size` is `0`.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bits![0, 1, 0, 0, 1];
	/// let mut iter = bits.rchunks(2);
	///
	/// assert_eq!(iter.next(), Some(bits![0, 1]));
	/// assert_eq!(iter.next(), Some(bits![1, 0]));
	/// assert_eq!(iter.next(), Some(bits![0]));
	/// assert!(iter.next().is_none());
	/// ```
	///
	/// [`.chunks()`]: Self::chunks
	/// [`.rchunks_exact()`]: Self::rchunks_exact
	/// [`.rchunks_mut()`]: Self::rchunks_mut
	#[inline]
	pub fn rchunks(&self, chunk_size: usize) -> RChunks<T, O> { unreachable!() 

}




	/// Splits a bit-slice in two parts at an index.
	///
	/// The returned bit-slices are `self[.. mid]` and `self[mid ..]`. `mid` is
	/// included in the right bit-slice, not the left.
	///
	/// If `mid` is `0` then the left bit-slice is empty; if it is `self.len()`
	/// then the right bit-slice is empty.
	///
	/// This method guarantees that even when either partition is empty, the
	/// encoded bit-pointer values of the bit-slice references is `&self[0]` and
	/// `&self[mid]`.
	///
	/// ## Original
	///
	/// [`slice::split_at`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at)
	///
	/// ## Panics
	///
	/// This panics if `mid` is greater than `self.len()`. It is allowed to be
	/// equal to the length, in which case the right bit-slice is simply empty.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bits![0, 0, 0, 1, 1, 1];
	/// let base = bits.as_bitptr();
	///
	/// let (a, b) = bits.split_at(0);
	/// assert_eq!(unsafe { a.as_bitptr().offset_from(base) }, 0);
	/// assert_eq!(unsafe { b.as_bitptr().offset_from(base) }, 0);
	///
	/// let (a, b) = bits.split_at(6);
	/// assert_eq!(unsafe { b.as_bitptr().offset_from(base) }, 6);
	///
	/// let (a, b) = bits.split_at(3);
	/// assert_eq!(a, bits![0; 3]);
	/// assert_eq!(b, bits![1; 3]);
	/// ```
	#[inline]
	pub fn split_at(&self, mid: usize) -> (&Self, &Self) { unreachable!() 


}


	/// Iterates over subslices separated by bits that match a predicate. The
	/// matched bit is *not* contained in the yielded bit-slices.
	///
	/// ## Original
	///
	/// [`slice::split`](https://doc.rust-lang.org/std/primitive.slice.html#method.split)
	///
	/// ## API Differences
	///
	/// The predicate function receives the index being tested as well as the
	/// bit value at that index. This allows the predicate to have more than one
	/// bit of information about the bit-slice being traversed.
	///
	/// ## Sibling Methods
	///
	/// - [`.split_mut()`] has the same splitting logic, but each yielded
	///   bit-slice is mutable.
	/// - [`.split_inclusive()`] includes the matched bit in the yielded
	///   bit-slice.
	/// - [`.rsplit()`] iterates from the back of the bit-slice instead of the
	///   front.
	/// - [`.splitn()`] times out after `n` yields.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bits![0, 1, 1, 0];
	/// //                     ^
	/// let mut iter = bits.split(|pos, _bit| pos % 3 == 2);
	///
	/// assert_eq!(iter.next().unwrap(), bits![0, 1]);
	/// assert_eq!(iter.next().unwrap(), bits![0]);
	/// assert!(iter.next().is_none());
	/// ```
	///
	/// If the first bit is matched, then an empty bit-slice will be the first
	/// item yielded by the iterator. Similarly, if the last bit in the
	/// bit-slice matches, then an empty bit-slice will be the last item
	/// yielded.
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bits![0, 0, 1];
	/// //                     ^
	/// let mut iter = bits.split(|_pos, bit| *bit);
	///
	/// assert_eq!(iter.next().unwrap(), bits![0; 2]);
	/// assert!(iter.next().unwrap().is_empty());
	/// assert!(iter.next().is_none());
	/// ```
	///
	/// If two matched bits are directly adjacent, then an empty bit-slice will
	/// be yielded between them:
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bits![1, 0, 0, 1];
	/// //                  ^  ^
	/// let mut iter = bits.split(|_pos, bit| !*bit);
	///
	/// assert_eq!(iter.next().unwrap(), bits![1]);
	/// assert!(iter.next().unwrap().is_empty());
	/// assert_eq!(iter.next().unwrap(), bits![1]);
	/// assert!(iter.next().is_none());
	/// ```
	///
	/// [`.rsplit()`]: Self::rsplit
	/// [`.splitn()`]: Self::splitn
	/// [`.split_inclusive()`]: Self::split_inclusive
	/// [`.split_mut()`]: Self::split_mut
	#[inline]
	pub fn split<F>(&self, pred: F) -> Split<T, O, F>
	where F: FnMut(usize, &bool) -> bool { unreachable!() 

}



















	#[inline]
	#[cfg(not(tarpaulin_include))]
	#[deprecated = "use `.clone_from_bitslice()` instead"]
	#[allow(missing_docs, clippy::missing_docs_in_private_items)]
	pub fn clone_from_slice<T2, O2>(&mut self, src: &BitSlice<T2, O2>)
	where
		T2: BitStore,
		O2: BitOrder,
	{ unreachable!() 

}

	#[inline]
	#[cfg(not(tarpaulin_include))]
	#[deprecated = "use `.copy_from_bitslice()` instead"]
	#[allow(missing_docs, clippy::missing_docs_in_private_items)]
	pub fn copy_from_slice(&mut self, src: &Self) { unreachable!() 

}




}

#[cfg(feature = "alloc")]
impl<T, O> BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{
	#[inline]
	#[deprecated = "use `.to_bitvec()` instead"]
	#[allow(missing_docs, clippy::missing_docs_in_private_items)]
	pub fn to_vec(&self) -> BitVec<T::Unalias, O> { unreachable!() 

}

	/// Creates a bit-vector by repeating a bit-slice `n` times.
	///
	/// ## Original
	///
	/// [`slice::repeat`](https://doc.rust-lang.org/std/primitive.slice.html#method.repeat)
	///
	/// ## Panics
	///
	/// This method panics if `self.len() * n` exceeds the `BitVec` capacity.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// assert_eq!(bits![0, 1].repeat(3), bitvec![0, 1, 0, 1, 0, 1]);
	/// ```
	///
	/// This panics by exceeding bit-vector maximum capacity:
	///
	/// ```rust,should_panic
	/// use bitvec::prelude::*;
	///
	/// bits![0, 1].repeat(BitSlice::<usize, Lsb0>::MAX_BITS);
	/// ```
	#[inline]
	pub fn repeat(&self, n: usize) -> BitVec<T::Unalias, O> { unreachable!() 











}

	/* As of 1.56, the `concat` and `join` methods use still-unstable traits
	 * to govern the collection of multiple subslices into one vector. These
	 * are possible to copy over and redefine locally, but unless a user asks
	 * for it, doing so is considered a low priority.
	 */
}

#[inline]
#[allow(missing_docs, clippy::missing_docs_in_private_items)]
#[deprecated = "use `BitSlice::from_element()` instead"]
pub fn from_ref<T, O>(elem: &T) -> &BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{ unreachable!() 

}

#[inline]
#[allow(missing_docs, clippy::missing_docs_in_private_items)]
#[deprecated = "use `BitSlice::from_element_mut()` instead"]
pub fn from_mut<T, O>(elem: &mut T) -> &mut BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{ unreachable!() 

}


#[inline]
#[doc = include_str!("../../doc/slice/from_raw_parts_mut.md")]
pub unsafe fn from_raw_parts_mut<'a, T, O>(
	data: BitPtr<Mut, T, O>,
	len: usize,
) -> Result<&'a mut BitSlice<T, O>, BitSpanError<T>>
where
	O: BitOrder,
	T: 'a + BitStore,
{ unreachable!() 

}

#[doc = include_str!("../../doc/slice/BitSliceIndex.md")]
pub trait BitSliceIndex<'a, T, O>
where
	T: BitStore,
	O: BitOrder,
{
	/// The output type of immutable access.
	type Immut;

	/// The output type of mutable access.
	type Mut;

	/// Immutably indexes into a bit-slice, returning `None` if `self` is out of
	/// bounds.
	///
	/// ## Original
	///
	/// [`SliceIndex::get`](core::slice::SliceIndex::get)
	fn get(self, bits: &'a BitSlice<T, O>) -> Option<Self::Immut>;

	/// Mutably indexes into a bit-slice, returning `None` if `self` is out of
	/// bounds.
	///
	/// ## Original
	///
	/// [`SliceIndex::get_mut`](core::slice::SliceIndex::get_mut)
	fn get_mut(self, bits: &'a mut BitSlice<T, O>) -> Option<Self::Mut>;

	/// Immutably indexes into a bit-slice without doing any bounds checking.
	///
	/// ## Original
	///
	/// [`SliceIndex::get_unchecked`](core::slice::SliceIndex::get_unchecked)
	///
	/// ## Safety
	///
	/// If `self` is not in bounds, then memory accesses through it are illegal
	/// and the program becomes undefined. You must ensure that `self` is
	/// appropriately within `0 .. bits.len()` at the call site.
	unsafe fn get_unchecked(self, bits: &'a BitSlice<T, O>) -> Self::Immut;

	/// Mutably indexes into a bit-slice without doing any bounds checking.
	///
	/// ## Original
	///
	/// [`SliceIndex::get_unchecked_mut`][0]
	///
	/// ## Safety
	///
	/// If `self` is not in bounds, then memory accesses through it bare illegal
	/// and the program becomes undefined. You must ensure that `self` is
	/// appropriately within `0 .. bits.len()` at the call site.
	///
	/// [0]: core::slice::SliceIndex::get_unchecked_mut
	unsafe fn get_unchecked_mut(self, bits: &'a mut BitSlice<T, O>)
	-> Self::Mut;

	/// Immutably indexes into a bit-slice, panicking if `self` is out of
	/// bounds.
	///
	/// ## Original
	///
	/// [`SliceIndex::index`](core::slice::SliceIndex::index)
	///
	/// ## Panics
	///
	/// Implementations are required to panic if `self` exceeds `bits.len()` in
	/// any way.
	fn index(self, bits: &'a BitSlice<T, O>) -> Self::Immut;

	/// Mutably indexes into a bit-slice, panicking if `self` is out of bounds.
	///
	/// ## Original
	///
	/// [`SliceIndex::index_mut`](core::slice::SliceIndex::index_mut)
	///
	/// ## Panics
	///
	/// Implementations are required to panic if `self` exceeds `bits.len()` in
	/// any way.
	fn index_mut(self, bits: &'a mut BitSlice<T, O>) -> Self::Mut;
}

impl<'a, T, O> BitSliceIndex<'a, T, O> for usize
where
	T: BitStore,
	O: BitOrder,
{
	type Immut = BitRef<'a, Const, T, O>;
	type Mut = BitRef<'a, Mut, T, O>;

	#[inline]
	fn get(self, bits: &'a BitSlice<T, O>) -> Option<Self::Immut> { unreachable!() 






}

	#[inline]
	fn get_mut(self, bits: &'a mut BitSlice<T, O>) -> Option<Self::Mut> { unreachable!() 






}

	#[inline]
	unsafe fn get_unchecked(self, bits: &'a BitSlice<T, O>) -> Self::Immut { unreachable!() 

}

	#[inline]
	unsafe fn get_unchecked_mut(
		self,
		bits: &'a mut BitSlice<T, O>,
	) -> Self::Mut { unreachable!() 

}

	#[inline]
	fn index(self, bits: &'a BitSlice<T, O>) -> Self::Immut { unreachable!() 



}

	#[inline]
	fn index_mut(self, bits: &'a mut BitSlice<T, O>) -> Self::Mut { unreachable!() 



}
}

/// Implements indexing on bit-slices by various range types.
macro_rules! range_impl {
	($r:ty { check $check:expr; select $select:expr; }) => {
		#[allow(clippy::redundant_closure_call)]
		impl<'a, T, O> BitSliceIndex<'a, T, O> for $r
		where
			O: BitOrder,
			T: BitStore,
		{
			type Immut = &'a BitSlice<T, O>;
			type Mut = &'a mut BitSlice<T, O>;

			#[inline]
			#[allow(
				clippy::blocks_in_if_conditions,
				clippy::redundant_closure_call
			)]
			fn get(self, bits: Self::Immut) -> Option<Self::Immut> {
				if ($check)(self.clone(), bits.as_bitspan()) {
					Some(unsafe { self.get_unchecked(bits) })
				}
				else {
					None
				}
			}

			#[inline]
			#[allow(
				clippy::blocks_in_if_conditions,
				clippy::redundant_closure_call
			)]
			fn get_mut(self, bits: Self::Mut) -> Option<Self::Mut> {
				if ($check)(self.clone(), bits.as_bitspan()) {
					Some(unsafe { self.get_unchecked_mut(bits) })
				}
				else {
					None
				}
			}

			#[inline]
			#[allow(clippy::redundant_closure_call)]
			unsafe fn get_unchecked(self, bits: Self::Immut) -> Self::Immut {
				($select)(self, bits.as_bitspan()).into_bitslice_ref()
			}

			#[inline]
			#[allow(clippy::redundant_closure_call)]
			unsafe fn get_unchecked_mut(self, bits: Self::Mut) -> Self::Mut {
				($select)(self, bits.as_mut_bitspan()).into_bitslice_mut()
			}

			#[inline]
			#[track_caller]
			fn index(self, bits: Self::Immut) -> Self::Immut {
				let r = self.clone();
				let l = bits.len();
				self.get(bits).unwrap_or_else(|| {
					panic!("range {:?} out of bounds: {}", r, l)
				})
			}

			#[inline]
			#[track_caller]
			fn index_mut(self, bits: Self::Mut) -> Self::Mut {
				let r = self.clone();
				let l = bits.len();
				self.get_mut(bits).unwrap_or_else(|| {
					panic!("range {:?} out of bounds: {}", r, l)
				})
			}
		}
	};
}

range_impl!(Range<usize> {
	check |Range { start, end }, span: BitSpan<_, _, _>| {
		let len = span.len();
		start <= len && end <= len && start <= end
	};

	select |Range { start, end }, span: BitSpan<_, _, _>| {
		span.to_bitptr().add(start).span_unchecked(end - start)
	};
});

range_impl!(RangeFrom<usize> {
	check |RangeFrom { start }, span: BitSpan<_, _, _>| {
		start <= span.len()
	};

	select |RangeFrom { start }, span: BitSpan<_, _, _>| {
		span.to_bitptr().add(start).span_unchecked(span.len() - start)
	};
});

range_impl!(RangeTo<usize> {
	check |RangeTo { end }, span: BitSpan<_, _, _>| {
		end <= span.len()
	};

	select |RangeTo { end }, mut span: BitSpan<_, _, _>| {
		span.set_len(end);
		span
	};
});

range_impl!(RangeInclusive<usize> {
	check |range: Self, span: BitSpan<_, _, _>| {
		let len = span.len();
		let start = *range.start();
		let end = *range.end();

		start < len && end < len && start <= end
	};

	select |range: Self, span: BitSpan<_, _, _>| {
		let start = *range.start();
		let end = *range.end();
		span.to_bitptr().add(start).span_unchecked(end + 1 - start)
	};
});

range_impl!(RangeToInclusive<usize> {
	check |RangeToInclusive { end }, span: BitSpan<_, _, _>| {
		end < span.len()
	};

	select |RangeToInclusive { end }, mut span: BitSpan<_, _, _>| {
		span.set_len(end + 1);
		span
	};
});

#[cfg(not(tarpaulin_include))]
impl<'a, T, O> BitSliceIndex<'a, T, O> for RangeFull
where
	T: BitStore,
	O: BitOrder,
{
	type Immut = &'a BitSlice<T, O>;
	type Mut = &'a mut BitSlice<T, O>;

	#[inline]
	fn get(self, bits: Self::Immut) -> Option<Self::Immut> { unreachable!() 

}

	#[inline]
	fn get_mut(self, bits: Self::Mut) -> Option<Self::Mut> { unreachable!() 

}

	#[inline]
	unsafe fn get_unchecked(self, bits: Self::Immut) -> Self::Immut { unreachable!() 

}

	#[inline]
	unsafe fn get_unchecked_mut(self, bits: Self::Mut) -> Self::Mut { unreachable!() 

}

	#[inline]
	fn index(self, bits: Self::Immut) -> Self::Immut { unreachable!() 

}

	#[inline]
	fn index_mut(self, bits: Self::Mut) -> Self::Mut { unreachable!() 

}
}
