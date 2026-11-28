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

impl<T, C> Consumer<T> for FlattenConsumer<C>
where
    C: UnindexedConsumer<T::Item>,
    T: IntoParallelIterator,
{
    type Folder = FlattenFolder<C, C::Result>;
    type Reducer = C::Reducer;
    type Result = C::Result;

    fn split_at(self, index: usize) -> (Self, Self, C::Reducer) { unreachable!() 






}

    fn into_folder(self) -> Self::Folder { unreachable!() 




}

    fn full(&self) -> bool { unreachable!() 

}
}

impl<T, C> UnindexedConsumer<T> for FlattenConsumer<C>
where
    C: UnindexedConsumer<T::Item>,
    T: IntoParallelIterator,
{
    fn split_off_left(&self) -> Self { unreachable!() 

}

    fn to_reducer(&self) -> Self::Reducer { unreachable!() 

}
}

struct FlattenFolder<C, R> {
    base: C,
    previous: Option<R>,
}

impl<T, C> Folder<T> for FlattenFolder<C, C::Result>
where
    C: UnindexedConsumer<T::Item>,
    T: IntoParallelIterator,
{
    type Result = C::Result;

    fn consume(self, item: T) -> Self { unreachable!() 
















}

    fn complete(self) -> Self::Result { unreachable!() 




}

    fn full(&self) -> bool { unreachable!() 

}
}
