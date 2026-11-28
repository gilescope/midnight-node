use alloc::vec::Vec;
use std::iter::Fuse;
use std::ops::Index;

use crate::size_hint::SizeHint;

#[derive(Debug, Clone)]
pub struct LazyBuffer<I: Iterator> {
    it: Fuse<I>,
    buffer: Vec<I::Item>,
}

impl<I> LazyBuffer<I>
where
    I: Iterator,
{
    






    



    



    



    








    






}

impl<I> LazyBuffer<I>
where
    I: Iterator,
    I::Item: Clone,
{
    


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
