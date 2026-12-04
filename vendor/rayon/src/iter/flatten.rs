use super::plumbing::*;
use super::*;

/// `Flatten` turns each element to a parallel iterator, then flattens these iterators
/// together. This struct is created by the [`flatten()`] method on [`ParallelIterator`].
///
/// [`flatten()`]: ParallelIterator::flatten()
#[must_use = "iterator adaptors are lazy and do nothing unless consumed"]
#[derive(Debug, Clone)]
pub struct Flatten<I> {
    base: I,
}

impl<I> Flatten<I> {
    /// Creates a new `Flatten` iterator.
    pub(super) fn new(base: I) -> Self { unreachable!() 

}
}

impl<I> ParallelIterator for Flatten<I>
where
    I: ParallelIterator<Item: IntoParallelIterator>,
{
    type Item = <I::Item as IntoParallelIterator>::Item;

    fn drive_unindexed<C>(self, consumer: C) -> C::Result
    where
        C: UnindexedConsumer<Self::Item>,
    { unreachable!() 


}
}

// ////////////////////////////////////////////////////////////////////////
// Consumer implementation

struct FlattenConsumer<C> {
    base: C,
}

impl<C> FlattenConsumer<C> {
    fn new(base: C) -> Self { unreachable!() 

}
}



struct FlattenFolder<C, R> {
    base: C,
    previous: Option<R>,
}

