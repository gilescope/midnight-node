//! The [`Write`] trait definition and implementations.

/// A type that writes byte slices.
pub trait Write {
    type Error;

    /// Write the whole byte slice.
    fn write_all(&mut self, buf: &[u8]) -> Result<(), Self::Error>;
}

impl<W: Write + ?Sized> Write for &mut W {
    type Error = W::Error;

    fn write_all(&mut self, buf: &[u8]) -> Result<(), Self::Error> { unreachable!() 

}
}

impl Write for &mut [u8] {
    type Error = EndOfSlice;

    fn write_all(&mut self, buf: &[u8]) -> Result<(), Self::Error> { unreachable!() 








}
}

#[cfg(feature = "alloc")]
impl Write for alloc::vec::Vec<u8> {
    type Error = core::convert::Infallible;

    fn write_all(&mut self, buf: &[u8]) -> Result<(), Self::Error> {
        self.extend_from_slice(buf);
        Ok(())
    }
}

/// Wrapper around a `Write` impl that keeps track of the write position.
#[derive(Debug)]
pub struct Cursor<W> {
    wrt: W,
    pos: usize
}

impl<W> Cursor<W> {
    pub fn new(w: W) -> Self { unreachable!() 

}

    /// Get the current position.
    pub fn position(&self) -> usize { unreachable!() 

}

    /// Set the current position.
    pub fn set_position(&mut self, pos: usize) { unreachable!() 

}

    /// Access the inner writer.
    pub fn get_ref(&self) -> &W { unreachable!() 

}

    /// Unique access to the inner writer.
    pub fn get_mut(&mut self) -> &mut W { unreachable!() 

}

    /// Deconstruct into the inner writer.
    pub fn into_inner(self) -> W { unreachable!() 

}
}

impl Write for Cursor<&mut [u8]> {
    type Error = EndOfSlice;

    fn write_all(&mut self, buf: &[u8]) -> Result<(), Self::Error> { unreachable!() 






}
}

impl<const N: usize> Write for Cursor<[u8; N]> {
    type Error = EndOfArray;

    fn write_all(&mut self, buf: &[u8]) -> Result<(), Self::Error> { unreachable!() 






}
}

#[cfg(feature = "alloc")]
impl Write for Cursor<alloc::boxed::Box<[u8]>> {
    type Error = EndOfSlice;

    fn write_all(&mut self, buf: &[u8]) -> Result<(), Self::Error> { unreachable!() 






}
}

/// An adapter for `std::io::Write` types that implements [`Write`].
#[cfg(feature = "std")]
#[derive(Debug)]
pub struct Writer<W>(W);

#[cfg(feature = "std")]
impl<W> Writer<W> {
    pub fn new(w: W) -> Self { unreachable!() 

}

    /// Access the inner writer.
    pub fn get_ref(&self) -> &W { unreachable!() 

}

    /// Unique access to the inner writer.
    pub fn get_mut(&mut self) -> &mut W { unreachable!() 

}

    /// Deconstruct into the inner writer.
    pub fn into_inner(self) -> W { unreachable!() 

}
}

#[cfg(feature = "std")]
impl<W: std::io::Write> Write for Writer<W> {
    type Error = std::io::Error;

    fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> { unreachable!() 

}
}

/// An error indicating the end of a slice.
#[derive(Debug)]
pub struct EndOfSlice(());

impl core::fmt::Display for EndOfSlice {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 

}
}

impl core::error::Error for EndOfSlice {}

/// An error indicating the end of an array.
#[derive(Debug)]
pub struct EndOfArray(());

impl core::fmt::Display for EndOfArray {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 

}
}

impl core::error::Error for EndOfArray {}
