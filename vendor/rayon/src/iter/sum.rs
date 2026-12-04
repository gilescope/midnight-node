use super::plumbing::*;
use super::ParallelIterator;

use std::iter::{self, Sum};
use std::marker::PhantomData;


fn add<T: Sum>(left: T, right: T) -> T { unreachable!() 

}

struct SumConsumer<S: Send> {
    _marker: PhantomData<*const S>,
}

unsafe impl<S: Send> Send for SumConsumer<S> {}

impl<S: Send> SumConsumer<S> {
    fn new() -> SumConsumer<S> { unreachable!() 



}
}




struct SumFolder<S> {
    sum: S,
}

