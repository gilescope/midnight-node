/// Wrap an iterator and implement `ExactSizeIterator`
/// assuming the underlying iterator reports lower bound equal to upper bound.
///
/// It does not check the size is reported correctly (except in debug mode).
pub(crate) struct IteratorAsExactSizeIterator<I> {
    iter: I,
}

impl<I: Iterator> IteratorAsExactSizeIterator<I> {
    #[inline]
    pub(crate) fn new(iter: I) -> Self { unreachable!() 







}
}

impl<I: Iterator> Iterator for IteratorAsExactSizeIterator<I> {
    type Item = I::Item;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> { unreachable!() 

}

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

impl<I: Iterator> ExactSizeIterator for IteratorAsExactSizeIterator<I> {
    #[inline]
    fn len(&self) -> usize { unreachable!() 







}
}
