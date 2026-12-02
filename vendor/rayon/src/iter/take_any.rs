use super::plumbing::*;
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

/// `TakeAny` is an iterator that iterates over `n` elements from anywhere in `I`.
/// This struct is created by the [`take_any()`] method on [`ParallelIterator`]
///
/// [`take_any()`]: ParallelIterator::take_any()
#[must_use = "iterator adaptors are lazy and do nothing unless consumed"]
#[derive(Clone, Debug)]
pub struct TakeAny<I> {
    base: I,
    count: usize,
}

impl<I> TakeAny<I> {
    /// Creates a new `TakeAny` iterator.
    pub(super) fn new(base: I, count: usize) -> Self { unreachable!() 

}
}

impl<I> ParallelIterator for TakeAny<I>
where
    I: ParallelIterator,
{
    type Item = I::Item;

    fn drive_unindexed<C>(self, consumer: C) -> C::Result
    where
        C: UnindexedConsumer<Self::Item>,
    { unreachable!() 





}
}

// ////////////////////////////////////////////////////////////////////////
// Consumer implementation

struct TakeAnyConsumer<'f, C> {
    base: C,
    count: &'f AtomicUsize,
}

impl<'f, T, C> Consumer<T> for TakeAnyConsumer<'f, C>
where
    C: Consumer<T>,
    T: Send,
{
    type Folder = TakeAnyFolder<'f, C::Folder>;
    type Reducer = C::Reducer;
    type Result = C::Result;

    fn split_at(self, index: usize) -> (Self, Self, Self::Reducer) { unreachable!() 









}

    fn into_folder(self) -> Self::Folder { unreachable!() 




}

    fn full(&self) -> bool { unreachable!() 

}
}

impl<'f, T, C> UnindexedConsumer<T> for TakeAnyConsumer<'f, C>
where
    C: UnindexedConsumer<T>,
    T: Send,
{
    fn split_off_left(&self) -> Self { unreachable!() 




}

    fn to_reducer(&self) -> Self::Reducer { unreachable!() 

}
}

struct TakeAnyFolder<'f, C> {
    base: C,
    count: &'f AtomicUsize,
}

fn checked_decrement(u: &AtomicUsize) -> bool { unreachable!() 


}

impl<'f, T, C> Folder<T> for TakeAnyFolder<'f, C>
where
    C: Folder<T>,
{
    type Result = C::Result;

    fn consume(mut self, item: T) -> Self { unreachable!() 




}

    fn consume_iter<I>(mut self, iter: I) -> Self
    where
        I: IntoIterator<Item = T>,
    { unreachable!() 





}

    fn complete(self) -> C::Result { unreachable!() 

}

    fn full(&self) -> bool { unreachable!() 

}
}
