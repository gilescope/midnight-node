use super::*;

use core::{
  ops::{Bound, RangeBounds},
  slice,
};

/// Draining iterator for [`ArrayVec`]
///
/// See [`ArrayVec::drain`](ArrayVec::drain)
pub struct ArrayVecDrain<'a, T: 'a + Default> {
  iter: slice::IterMut<'a, T>,
}

impl<'a, T: 'a + Default> ArrayVecDrain<'a, T> {
  pub(crate) fn new<A, R>(arr: &'a mut ArrayVec<A>, range: R) -> Self
  where
    A: Array<Item = T>,
    R: RangeBounds<usize>,
  { unreachable!() 


































}
}

impl<'a, T: 'a + Default> DoubleEndedIterator for ArrayVecDrain<'a, T> {
  #[inline]
  fn next_back(&mut self) -> Option<Self::Item> { unreachable!() 

}

  #[inline]
  fn nth_back(&mut self, n: usize) -> Option<Self::Item> { unreachable!() 

}
}

impl<'a, T: 'a + Default> Iterator for ArrayVecDrain<'a, T> {
  type Item = T;
  #[inline]
  fn next(&mut self) -> Option<Self::Item> { unreachable!() 

}
  #[inline]
  fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
  #[inline]
  fn nth(&mut self, n: usize) -> Option<Self::Item> { unreachable!() 

}
  #[inline]
  fn last(self) -> Option<Self::Item> { unreachable!() 

}
  #[inline]
  fn for_each<F>(self, f: F)
  where
    F: FnMut(Self::Item),
  { unreachable!() 

}
}

impl<'a, T: 'a + Default> FusedIterator for ArrayVecDrain<'a, T> {}
impl<'a, T: 'a + Default> ExactSizeIterator for ArrayVecDrain<'a, T> {}
/* No need to impl Drop! */
