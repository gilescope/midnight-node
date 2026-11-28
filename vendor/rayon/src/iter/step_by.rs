use super::plumbing::*;
use super::*;
use std::iter;

/// `StepBy` is an iterator that skips `n` elements between each yield, where `n` is the given step.
/// This struct is created by the [`step_by()`] method on [`IndexedParallelIterator`]
///
/// [`step_by()`]: IndexedParallelIterator::step_by()
#[must_use = "iterator adaptors are lazy and do nothing unless consumed"]
#[derive(Debug, Clone)]
pub struct StepBy<I> {
    base: I,
    step: usize,
}

impl<I> StepBy<I> {
    /// Creates a new `StepBy` iterator.
    pub(super) fn new(base: I, step: usize) -> Self { unreachable!() 

}
}

impl<I> ParallelIterator for StepBy<I>
where
    I: IndexedParallelIterator,
{
    type Item = I::Item;

    fn drive_unindexed<C>(self, consumer: C) -> C::Result
    where
        C: UnindexedConsumer<Self::Item>,
    { unreachable!() 

}

    fn opt_len(&self) -> Option<usize> { unreachable!() 

}
}

impl<I> IndexedParallelIterator for StepBy<I>
where
    I: IndexedParallelIterator,
{
    fn drive<C: Consumer<Self::Item>>(self, consumer: C) -> C::Result { unreachable!() 

}

    fn len(&self) -> usize { unreachable!() 

}

    fn with_producer<CB>(self, callback: CB) -> CB::Output
    where
        CB: ProducerCallback<Self::Item>,
    { unreachable!() 






























}
}

// ////////////////////////////////////////////////////////////////////////
// Producer implementation

struct StepByProducer<P> {
    base: P,
    step: usize,
    len: usize,
}

impl<P> Producer for StepByProducer<P>
where
    P: Producer,
{
    type Item = P::Item;
    type IntoIter = iter::StepBy<P::IntoIter>;

    fn into_iter(self) -> Self::IntoIter { unreachable!() 

}

    fn split_at(self, index: usize) -> (Self, Self) { unreachable!() 















}

    fn min_len(&self) -> usize { unreachable!() 

}

    fn max_len(&self) -> usize { unreachable!() 

}
}
