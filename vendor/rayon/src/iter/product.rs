use super::plumbing::*;
use super::ParallelIterator;

use std::iter::{self, Product};
use std::marker::PhantomData;


fn mul<T: Product>(left: T, right: T) -> T { unreachable!() 

}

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

