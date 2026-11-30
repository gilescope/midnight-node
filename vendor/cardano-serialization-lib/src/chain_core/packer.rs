//! Tooling for packing and unpacking from streams
//!
//! This will allow us to expose some standard way of serializing
//! data.

const INITIAL_BUFFERED_CAPACITY: usize = 2048;

pub struct Codec<I>(I);
impl<I> Codec<I> {
    pub fn new(inner: I) -> Self { unreachable!() 

}

    pub fn into_inner(self) -> I { unreachable!() 

}
}

pub struct Buffered<I: std::io::Write>(I, Codec<Vec<u8>>);

pub struct Hole<T> {
    _marker: std::marker::PhantomData<T>,
    start: usize,
    end: usize,
}

impl<R: std::io::BufRead> Codec<R> {
    #[inline]
    pub fn get_u8(&mut self) -> std::io::Result<u8> { unreachable!() 



}
    #[inline]
    pub fn get_u16(&mut self) -> std::io::Result<u16> { unreachable!() 



}
    #[inline]
    pub fn get_u32(&mut self) -> std::io::Result<u32> { unreachable!() 



}
    #[inline]
    pub fn get_u64(&mut self) -> std::io::Result<u64> { unreachable!() 



}
    #[inline]
    pub fn get_u128(&mut self) -> std::io::Result<u128> { unreachable!() 



}
    #[inline]
    pub fn get_bytes(&mut self, n: usize) -> std::io::Result<Vec<u8>> { unreachable!() 



}
}
impl<W: std::io::Write> Codec<W> {
    #[inline]
    pub fn buffered(self) -> Buffered<W> { unreachable!() 

}

    #[inline]
    pub fn put_u8(&mut self, v: u8) -> std::io::Result<()> { unreachable!() 

}
    #[inline]
    pub fn put_u16(&mut self, v: u16) -> std::io::Result<()> { unreachable!() 

}
    #[inline]
    pub fn put_u32(&mut self, v: u32) -> std::io::Result<()> { unreachable!() 

}
    #[inline]
    pub fn put_u64(&mut self, v: u64) -> std::io::Result<()> { unreachable!() 

}
    #[inline]
    pub fn put_u128(&mut self, v: u128) -> std::io::Result<()> { unreachable!() 

}
}
impl<W: std::io::Write> Buffered<W> {
    #[inline]
    pub fn hole<T>(&mut self, len: usize) -> std::io::Result<Hole<T>> { unreachable!() 










}

    #[inline]
    pub fn into_inner(self) -> std::io::Result<Codec<W>> { unreachable!() 




}

    #[inline]
    pub fn fill_hole_u8(&mut self, hole: Hole<u8>, value: u8) { unreachable!() 

}
    #[inline]
    pub fn fill_hole_u16(&mut self, hole: Hole<u16>, value: u16) { unreachable!() 

}
    #[inline]
    pub fn fill_hole_u32(&mut self, hole: Hole<u32>, value: u32) { unreachable!() 

}
    #[inline]
    pub fn fill_hole_u64(&mut self, hole: Hole<u64>, value: u64) { unreachable!() 

}
    #[inline]
    pub fn fill_hole_u128(&mut self, hole: Hole<u128>, value: u128) { unreachable!() 

}

    #[inline]
    pub fn buffered_len(&self) -> usize { unreachable!() 

}
}

impl<R: std::io::Read> std::io::Read for Codec<R> {
    #[inline]
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> { unreachable!() 

}
}
impl<BR: std::io::BufRead> std::io::BufRead for Codec<BR> {
    #[inline]
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> { unreachable!() 

}
    #[inline]
    fn consume(&mut self, amt: usize) { unreachable!() 

}
}
impl<W: std::io::Write> std::io::Write for Codec<W> {
    #[inline]
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> { unreachable!() 

}
    #[inline]
    fn flush(&mut self) -> std::io::Result<()> { unreachable!() 

}
}
impl<W: std::io::Write> std::io::Write for Buffered<W> {
    #[inline]
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> { unreachable!() 

}
    #[inline]
    fn flush(&mut self) -> std::io::Result<()> { unreachable!() 

}
}
impl<I: std::io::Write> std::ops::Deref for Buffered<I> {
    type Target = Codec<Vec<u8>>;
    #[inline]
    fn deref(&self) -> &Self::Target { unreachable!() 

}
}
impl<I: std::io::Write> std::ops::DerefMut for Buffered<I> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target { unreachable!() 

}
}
