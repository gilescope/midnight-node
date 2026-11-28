//! Bit manipulation for BIP39 derivation
//!
//! Adapted from the `bip39` crate

use alloc::{string::String, vec::Vec};
use core::marker::PhantomData;

pub(crate) trait IterExt: Iterator {
    fn join<R>(&mut self, glue: &str) -> R
    where
        R: From<String>,
        Self::Item: AsRef<str>,
    { unreachable!() 

















}

    fn bits<Out>(self) -> BitIter<Self::Item, Out, Self>
    where
        Out: Bits,
        Self::Item: Bits,
        Self: Sized,
    { unreachable!() 

}
}

impl<I: Iterator> IterExt for I {}

pub(crate) trait Bits {
    const SIZE: usize;

    fn bits(self) -> u32;
}

impl Bits for u8 {
    const SIZE: usize = 8;

    fn bits(self) -> u32 { unreachable!() 

}
}

impl<'a> Bits for &'a u8 {
    const SIZE: usize = 8;

    fn bits(self) -> u32 { unreachable!() 

}
}

#[derive(Clone, Copy, Debug)]
pub struct Bits11(u16);

impl Bits for Bits11 {
    const SIZE: usize = 11;

    fn bits(self) -> u32 { unreachable!() 

}
}

impl From<u16> for Bits11 {
    fn from(val: u16) -> Self { unreachable!() 

}
}

impl From<Bits11> for u16 {
    fn from(val: Bits11) -> Self { unreachable!() 

}
}

pub(crate) struct BitWriter {
    offset: usize,
    remainder: u32,
    inner: Vec<u8>,
}

impl BitWriter {
    pub fn with_capacity(capacity: usize) -> Self { unreachable!() 











}

    pub fn push<B: Bits>(&mut self, source: B) { unreachable!() 










}

    pub fn into_bytes(mut self) -> Vec<u8> { unreachable!() 





}
}

pub(crate) struct BitIter<In: Bits, Out: Bits, I: Iterator<Item = In> + Sized> {
    _phantom: PhantomData<Out>,
    source: I,
    read: usize,
    buffer: u64,
}

impl<In, Out, I> BitIter<In, Out, I>
where
    In: Bits,
    Out: Bits,
    I: Iterator<Item = In>,
{
    fn new(source: I) -> Self { unreachable!() 






}
}

impl<In, Out, I> Iterator for BitIter<In, Out, I>
where
    In: Bits,
    Out: Bits + From<u16>,
    I: Iterator<Item = In>,
{
    type Item = Out;

    fn next(&mut self) -> Option<Out> { unreachable!() 












}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 






}
}
