use super::plumbing::*;
use super::*;
use std::cell::Cell;
use std::iter::{self, Fuse};

/// `Intersperse` is an iterator that inserts a particular item between each
/// item of the adapted iterator.  This struct is created by the
/// [`intersperse()`] method on [`ParallelIterator`]
///
/// [`intersperse()`]: ParallelIterator::intersperse()
#[must_use = "iterator adaptors are lazy and do nothing unless consumed"]
#[derive(Clone, Debug)]
pub struct Intersperse<I>
where
    I: ParallelIterator,
{
    base: I,
    item: I::Item,
}

impl<I> Intersperse<I>
where
    I: ParallelIterator<Item: Clone>,
{
    /// Creates a new `Intersperse` iterator
    pub(super) fn new(base: I, item: I::Item) -> Self { unreachable!() 

}
}

impl<I> ParallelIterator for Intersperse<I>
where
    I: ParallelIterator<Item: Clone>,
{
    type Item = I::Item;

    fn drive_unindexed<C>(self, consumer: C) -> C::Result
    where
        C: UnindexedConsumer<I::Item>,
    { unreachable!() 


}

    fn opt_len(&self) -> Option<usize> { unreachable!() 




}
}

impl<I> IndexedParallelIterator for Intersperse<I>
where
    I: IndexedParallelIterator<Item: Clone>,
{
    fn drive<C>(self, consumer: C) -> C::Result
    where
        C: Consumer<Self::Item>,
    { unreachable!() 


}

    fn len(&self) -> usize { unreachable!() 






}

    fn with_producer<CB>(self, callback: CB) -> CB::Output
    where
        CB: ProducerCallback<Self::Item>,
    { unreachable!() 




























}
}

struct IntersperseProducer<P>
where
    P: Producer,
{
    base: P,
    item: P::Item,
    len: usize,
    clone_first: bool,
}

impl<P> IntersperseProducer<P>
where
    P: Producer,
{
    fn new(base: P, item: P::Item, len: usize) -> Self { unreachable!() 






}
}

impl<P> Producer for IntersperseProducer<P>
where
    P: Producer<Item: Clone + Send>,
{
    type Item = P::Item;
    type IntoIter = IntersperseIter<P::IntoIter>;

    fn into_iter(self) -> Self::IntoIter { unreachable!() 









}

    fn min_len(&self) -> usize { unreachable!() 

}
    fn max_len(&self) -> usize { unreachable!() 

}

    fn split_at(self, index: usize) -> (Self, Self) { unreachable!() 


























}

    fn fold_with<F>(self, folder: F) -> F
    where
        F: Folder<Self::Item>,
    { unreachable!() 






}
}

struct IntersperseIter<I>
where
    I: Iterator,
{
    base: Fuse<I>,
    item: I::Item,
    clone_first: bool,
    clone_last: bool,
}

impl<I> Iterator for IntersperseIter<I>
where
    I: DoubleEndedIterator<Item: Clone> + ExactSizeIterator,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 













}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 


}
}

impl<I> DoubleEndedIterator for IntersperseIter<I>
where
    I: DoubleEndedIterator<Item: Clone> + ExactSizeIterator,
{
    fn next_back(&mut self) -> Option<Self::Item> { unreachable!() 













}
}

impl<I> ExactSizeIterator for IntersperseIter<I>
where
    I: DoubleEndedIterator<Item: Clone> + ExactSizeIterator,
{
    fn len(&self) -> usize { unreachable!() 


}
}

struct IntersperseConsumer<C, T> {
    base: C,
    item: T,
    clone_first: Cell<bool>,
}

impl<C, T> IntersperseConsumer<C, T>
where
    C: Consumer<T>,
{
    fn new(base: C, item: T) -> Self { unreachable!() 





}
}

impl<C, T> Consumer<T> for IntersperseConsumer<C, T>
where
    C: Consumer<T>,
    T: Clone + Send,
{
    type Folder = IntersperseFolder<C::Folder, T>;
    type Reducer = C::Reducer;
    type Result = C::Result;

    fn split_at(mut self, index: usize) -> (Self, Self, Self::Reducer) { unreachable!() 












}

    fn into_folder(self) -> Self::Folder { unreachable!() 





}

    fn full(&self) -> bool { unreachable!() 

}
}

impl<C, T> UnindexedConsumer<T> for IntersperseConsumer<C, T>
where
    C: UnindexedConsumer<T>,
    T: Clone + Send,
{
    fn split_off_left(&self) -> Self { unreachable!() 







}

    fn to_reducer(&self) -> Self::Reducer { unreachable!() 

}
}

struct IntersperseFolder<C, T> {
    base: C,
    item: T,
    clone_first: bool,
}

impl<C, T> Folder<T> for IntersperseFolder<C, T>
where
    C: Folder<T>,
    T: Clone,
{
    type Result = C::Result;

    fn consume(mut self, item: T) -> Self { unreachable!() 










}

    fn consume_iter<I>(self, iter: I) -> Self
    where
        I: IntoIterator<Item = T>,
    { unreachable!() 
















}

    fn complete(self) -> C::Result { unreachable!() 

}

    fn full(&self) -> bool { unreachable!() 

}
}
