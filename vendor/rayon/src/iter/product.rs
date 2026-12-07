use super::plumbing::*;
use super::ParallelIterator;

use std::iter::Product;
use std::marker::PhantomData;






struct ProductConsumer<P: Send> {
    _marker: PhantomData<*const P>,
}

unsafe impl<P: Send> Send for ProductConsumer<P> {}

impl<P: Send> ProductConsumer<P> {
    fn new() -> ProductConsumer<P> { unreachable!() 



}
}




struct ProductFolder<P> {
    product: P,
}

