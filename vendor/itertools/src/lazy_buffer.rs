use alloc::vec::Vec;
use std::iter::Fuse;
use std::ops::Index;

use crate::size_hint::{self, SizeHint};

#[derive(Debug, Clone)]
pub struct LazyBuffer<I: Iterator> {
    it: Fuse<I>,
    buffer: Vec<I::Item>,
}

impl<I> LazyBuffer<I>
where
    I: Iterator,
{
    pub fn new(it: I) -> Self { unreachable!() 




}

    pub fn len(&self) -> usize { unreachable!() 

}

    pub fn size_hint(&self) -> SizeHint { unreachable!() 

}

    pub fn count(self) -> usize { unreachable!() 

}

    pub fn get_next(&mut self) -> bool { unreachable!() 






}

    pub fn prefill(&mut self, len: usize) { unreachable!() 





}
}

impl<I> LazyBuffer<I>
where
    I: Iterator,
    I::Item: Clone,
{
    pub fn get_at(&self, indices: &[usize]) -> Vec<I::Item> { unreachable!() 

}

    pub fn get_array<const K: usize>(&self, indices: [usize; K]) -> [I::Item; K] { unreachable!() 

}
}

impl<I, J> Index<J> for LazyBuffer<I>
where
    I: Iterator,
    I::Item: Sized,
    Vec<I::Item>: Index<J>,
{
    type Output = <Vec<I::Item> as Index<J>>::Output;

    fn index(&self, index: J) -> &Self::Output { unreachable!() 

}
}
