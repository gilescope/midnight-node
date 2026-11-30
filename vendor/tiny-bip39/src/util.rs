use unicode_normalization::Decompositions;

pub(crate) trait IterExt: Iterator {
    fn join<R>(&mut self, glue: &str) -> R
    where
        R: From<String>,
        Self::Item: Joinable,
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

pub(crate) trait Joinable {
    fn write_into(self, buf: &mut String);
}

/// Allow iterator joining on str slices
impl Joinable for &str {
    fn write_into(self, buf: &mut String) { unreachable!() 

}
}

/// Allow iterator joining on unicode_normalization iterators
impl<I: Iterator<Item = char>> Joinable for Decompositions<I> {
    fn write_into(self, buf: &mut String) { unreachable!() 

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

    pub fn len(&self) -> usize { unreachable!() 

}

    pub fn into_bytes(mut self) -> Vec<u8> { unreachable!() 





}
}

pub(crate) struct BitIter<In: Bits, Out: Bits, I: Iterator<Item = In> + Sized> {
    _phantom: ::std::marker::PhantomData<Out>,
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

/// Extract the first `bits` from the `source` byte
pub(crate) fn checksum(source: u8, bits: u8) -> u8 { unreachable!() 



}
