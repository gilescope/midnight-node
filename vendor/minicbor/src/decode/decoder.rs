#![allow(clippy::unusual_byte_groupings)]

use crate::{ARRAY, BREAK, BYTES, MAP, SIMPLE, TAGGED, TEXT, SIGNED, UNSIGNED};
use crate::data::{Int, Tag, Type};
use crate::decode::{Decode, Error};
use core::{marker, str};

/// A non-allocating CBOR decoder.
#[derive(Debug, Clone)]
pub struct Decoder<'b> {
    buf: &'b [u8],
    pos: usize
}

impl<'b> Decoder<'b> {
    /// Construct a `Decoder` for the given byte slice.
    pub fn new(bytes: &'b [u8]) -> Self { unreachable!() 

}

    /// Decode any type that implements [`Decode`].
    pub fn decode<T: Decode<'b, ()>>(&mut self) -> Result<T, Error> { unreachable!() 

}

    /// Decode any type that implements [`Decode`].
    pub fn decode_with<C, T: Decode<'b, C>>(&mut self, ctx: &mut C) -> Result<T, Error> { unreachable!() 

}

    /// Get the current decode position.
    pub fn position(&self) -> usize { unreachable!() 

}

    /// Set the current decode position.
    pub fn set_position(&mut self, pos: usize) { unreachable!() 

}

    /// Get a reference to the input bytes.
    pub fn input(&self) -> &'b [u8] { unreachable!() 

}

    /// Get a decoding probe to look ahead what is coming next.
    ///
    /// This will not affect the decoding state of `self` and after the
    /// returned `Probe` has been dropped, decoding can continue from
    /// its current position as if `probe` was never called.
    pub fn probe<'a>(&'a mut self) -> Probe<'a, 'b> { unreachable!() 




}

    /// Decode a `bool` value.
    pub fn bool(&mut self) -> Result<bool, Error> { unreachable!() 






}

    /// Decode a `u8` value.
    pub fn u8(&mut self) -> Result<u8, Error> { unreachable!() 









}

    /// Decode a `u16` value.
    pub fn u16(&mut self) -> Result<u16, Error> { unreachable!() 









}

    /// Decode a `u32` value.
    pub fn u32(&mut self) -> Result<u32, Error> { unreachable!() 









}

    /// Decode a `u64` value.
    pub fn u64(&mut self) -> Result<u64, Error> { unreachable!() 



}

    /// Decode an `i8` value.
    pub fn i8(&mut self) -> Result<i8, Error> { unreachable!() 














}

    /// Decode an `i16` value.
    pub fn i16(&mut self) -> Result<i16, Error> { unreachable!() 














}

    /// Decode an `i32` value.
    pub fn i32(&mut self) -> Result<i32, Error> { unreachable!() 














}

    /// Decode an `i64` value.
    pub fn i64(&mut self) -> Result<i64, Error> { unreachable!() 














}

    /// Decode a CBOR integer.
    ///
    /// See [`Int`] for details regarding the value range of CBOR integers.
    pub fn int(&mut self) -> Result<Int, Error> { unreachable!() 














}

    /// Decode a half float (`f16`) and return it in an `f32`.
    ///
    /// Only available when the feature `half` is present.
    #[cfg(feature = "half")]
    pub fn f16(&mut self) -> Result<f32, Error> { unreachable!() 






}

    /// Decode an `f32` value.
    pub fn f32(&mut self) -> Result<f32, Error> { unreachable!() 










}

    /// Decode an `f64` value.
    pub fn f64(&mut self) -> Result<f64, Error> { unreachable!() 











}

    /// Decode a `char` value.
    pub fn char(&mut self) -> Result<char, Error> { unreachable!() 



}

    /// Decode a byte slice.
    ///
    /// This only decodes byte slices of definite lengths.
    /// See [`Decoder::bytes_iter`] for indefinite byte slice support.
    pub fn bytes(&mut self) -> Result<&'b [u8], Error> { unreachable!() 









}

    /// Iterate over byte slices.
    ///
    /// This supports indefinite byte slices by returing a byte slice on each
    /// iterator step. If a single definite slice is decoded the iterator will
    /// only yield one item.
    pub fn bytes_iter(&mut self) -> Result<BytesIter<'_, 'b>, Error> { unreachable!() 














}

    /// Decode a string slice.
    ///
    /// This only decodes string slices of definite lengths.
    /// See [`Decoder::str_iter`] for indefinite string slice support.
    pub fn str(&mut self) -> Result<&'b str, Error> { unreachable!() 










}

    /// Iterate over string slices.
    ///
    /// This supports indefinite string slices by returing a string slice on
    /// each iterator step. If a single definite slice is decoded the iterator
    /// will only yield one item.
    pub fn str_iter(&mut self) -> Result<StrIter<'_, 'b>, Error> { unreachable!() 














}

    /// Begin decoding an array.
    ///
    /// CBOR arrays are heterogenous collections and may be of indefinite
    /// length. If the length is known it is returned as a `Some`, for
    /// indefinite arrays a `None` is returned.
    pub fn array(&mut self) -> Result<Option<u64>, Error> { unreachable!() 











}

    /// Iterate over all array elements.
    ///
    /// This supports indefinite and definite length arrays and uses the
    /// [`Decode`] trait to decode each element. Consequently *only
    /// homogenous arrays are supported by this method*.
    pub fn array_iter<T>(&mut self) -> Result<ArrayIter<'_, 'b, T>, Error>
    where
        T: Decode<'b, ()>
    { unreachable!() 


}

    /// Iterate over all array elements.
    ///
    /// This supports indefinite and definite length arrays and uses the
    /// [`Decode`] trait to decode each element. Consequently *only
    /// homogenous arrays are supported by this method*.
    pub fn array_iter_with<'a, C, T>(&'a mut self, ctx: &'a mut C) -> Result<ArrayIterWithCtx<'a, 'b, C, T>, Error>
    where
        T: Decode<'b, C>
    { unreachable!() 


}

    /// Begin decoding a map.
    ///
    /// CBOR maps are heterogenous collections (both in keys and in values)
    /// and may be of indefinite length. If the length is known it is returned
    /// as a `Some`, for indefinite maps a `None` is returned.
    pub fn map(&mut self) -> Result<Option<u64>, Error> { unreachable!() 











}

    /// Iterate over all map entries.
    ///
    /// This supports indefinite and definite length maps and uses the
    /// [`Decode`] trait to decode each key and value. Consequently *only
    /// homogenous maps are supported by this method*.
    pub fn map_iter<K, V>(&mut self) -> Result<MapIter<'_, 'b, K, V>, Error>
    where
        K: Decode<'b, ()>,
        V: Decode<'b, ()>
    { unreachable!() 


}

    /// Iterate over all map entries.
    ///
    /// This supports indefinite and definite length maps and uses the
    /// [`Decode`] trait to decode each key and value. Consequently *only
    /// homogenous maps are supported by this method*.
    pub fn map_iter_with<'a, C, K, V>(&'a mut self, ctx: &'a mut C) -> Result<MapIterWithCtx<'a, 'b, C, K, V>, Error>
    where
        K: Decode<'b, C>,
        V: Decode<'b, C>
    { unreachable!() 


}

    /// Decode a CBOR tag.
    pub fn tag(&mut self) -> Result<Tag, Error> { unreachable!() 








}

    /// Decode a CBOR null value.
    pub fn null(&mut self) -> Result<(), Error> { unreachable!() 







}

    /// Decode a CBOR undefined value.
    pub fn undefined(&mut self) -> Result<(), Error> { unreachable!() 







}

    /// Decode a CBOR simple value.
    pub fn simple(&mut self) -> Result<u8, Error> { unreachable!() 








}

    /// Inspect the CBOR type at the current position.
    pub fn datatype(&self) -> Result<Type, Error> { unreachable!() 

}

    /// Iterate over a series of CBOR tokens.
    #[cfg(feature = "half")]
    pub fn tokens<'a>(&'a mut self) -> crate::decode::Tokenizer<'a, 'b> { unreachable!() 

}

    /// Skip over the current CBOR value.
    #[cfg(feature = "alloc")]
    pub fn skip(&mut self) -> Result<(), Error> { unreachable!() 











































































































}

    /// Skip over the current CBOR value.
    ///
    /// Without feature `alloc`, skipping over maps or arrays that contain an
    /// indefinite-length map or array will return an error.
    #[cfg(not(feature = "alloc"))]
    pub fn skip(&mut self) -> Result<(), Error> { unreachable!() 


















































}

    /// Decode a `u64` value beginning with `b`.
    pub(crate) fn unsigned(&mut self, b: u8, p: usize) -> Result<u64, Error> { unreachable!() 










}

    /// Get the byte at the current position.
    fn current(&self) -> Result<u8, Error> { unreachable!() 




}

    /// Consume and return the byte at the current position.
    fn read(&mut self) -> Result<u8, Error> { unreachable!() 





}

    /// Peek to the next byte.
    fn peek(&self) -> Result<u8, Error> { unreachable!() 



}

    /// Consume and return *n* bytes starting at the current position.
    fn read_slice(&mut self, n: usize) -> Result<&'b [u8], Error> { unreachable!() 





}

    /// Consume and return *N* bytes starting at the current position.
    fn read_array<const N: usize>(&mut self) -> Result<[u8; N], Error> { unreachable!() 





}

    /// Map the given byte to a [`Type`].
    fn type_of(&self, n: u8) -> Result<Type, Error> { unreachable!() 





























}
}

/// An iterator over byte slices.
///
/// Returned from [`Decoder::bytes_iter`].
#[derive(Debug)]
pub struct BytesIter<'a, 'b> {
    decoder: &'a mut Decoder<'b>,
    state: State<usize>
}

impl<'a, 'b> Iterator for BytesIter<'a, 'b> {
    type Item = Result<&'b [u8], Error>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 















}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 





}
}

/// An iterator over string slices.
///
/// Returned from [`Decoder::str_iter`].
#[derive(Debug)]
pub struct StrIter<'a, 'b> {
    decoder: &'a mut Decoder<'b>,
    state: State<usize>,
    pos: usize
}

impl<'a, 'b> Iterator for StrIter<'a, 'b> {
    type Item = Result<&'b str, Error>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 

















}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 





}
}

/// An iterator over array elements.
///
/// Returned from [`Decoder::array_iter`].
#[derive(Debug)]
pub struct ArrayIter<'a, 'b, T> {
    decoder: &'a mut Decoder<'b>,
    state: State<u64>,
    _mark: marker::PhantomData<fn(T)>
}

impl<'a, 'b, T: Decode<'b, ()>> Iterator for ArrayIter<'a, 'b, T> {
    type Item = Result<T, Error>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 















}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

/// An iterator over array elements.
///
/// Returned from [`Decoder::array_iter_with`].
#[derive(Debug)]
pub struct ArrayIterWithCtx<'a, 'b, C, T> {
    decoder: &'a mut Decoder<'b>,
    ctx: &'a mut C,
    state: State<u64>,
    _mark: marker::PhantomData<fn(T)>
}

impl<'a, 'b, C, T: Decode<'b, C>> Iterator for ArrayIterWithCtx<'a, 'b, C, T> {
    type Item = Result<T, Error>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 















}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

/// An iterator over map entries.
///
/// Returned from [`Decoder::map_iter`].
#[derive(Debug)]
pub struct MapIter<'a, 'b, K, V> {
    decoder: &'a mut Decoder<'b>,
    state: State<u64>,
    _mark: marker::PhantomData<fn(K, V)>
}

impl<'a, 'b, K, V> Iterator for MapIter<'a, 'b, K, V>
where
    K: Decode<'b, ()>,
    V: Decode<'b, ()>
{
    type Item = Result<(K, V), Error>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 






















}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

/// An iterator over map entries.
///
/// Returned from [`Decoder::map_iter_with`].
#[derive(Debug)]
pub struct MapIterWithCtx<'a, 'b, C, K, V> {
    decoder: &'a mut Decoder<'b>,
    ctx: &'a mut C,
    state: State<u64>,
    _mark: marker::PhantomData<fn(K, V)>
}

impl<'a, 'b, C, K, V> Iterator for MapIterWithCtx<'a, 'b, C, K, V>
where
    K: Decode<'b, C>,
    V: Decode<'b, C>
{
    type Item = Result<(K, V), Error>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 






















}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

/// Iterator state.
#[derive(Debug, Copy, Clone)]
enum State<T> {
    /// Definite length.
    Def(T),
    /// End of iteration.
    End,
    /// Indefinite length.
    Indef
}

impl<T> From<Option<T>> for State<T> {
    fn from(val: Option<T>) -> Self { unreachable!() 





}
}

impl<T> State<T>
where
    usize: TryFrom<T>
{
    fn into_size_hint(self) -> (usize, Option<usize>) { unreachable!() 









}
}

/// A decoding probe to to look ahead what comes next.
///
/// A `Probe` derefs to [`Decoder`] and thus can be used like one without
/// affecting the decoder from which it was created.
//
// The current implementation just clones `Decoder` as it is very cheap
// to do so. `Probe` is nevertheless introduced to discourage use of
// `Decoder::clone` in client code for this purpose so that it stays
// independent of the current implementation.
// With a more heavyweight `Decoder`, `Probe` could only store a reference
// and the current position which it restores in a `Drop` impl.
#[derive(Debug)]
pub struct Probe<'a, 'b> {
    decoder: Decoder<'b>,
    _marker: marker::PhantomData<&'a mut ()>
}

impl<'b> core::ops::Deref for Probe<'_, 'b> {
    type Target = Decoder<'b>;

    fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl<'b> core::ops::DerefMut for Probe<'_, 'b> {
    fn deref_mut(&mut self) -> &mut Self::Target { unreachable!() 

}
}

/// Get the major type info of the given byte (highest 3 bits).
pub(crate) fn type_of(b: u8) -> u8 { unreachable!() 

}

/// Get the additionl type info of the given byte (lowest 5 bits).
pub(crate) fn info_of(b: u8) -> u8 { unreachable!() 

}

fn u64_to_usize(n: u64, pos: usize) -> Result<usize, Error> { unreachable!() 

}

fn try_as<A, B>(val: A, msg: &'static str, pos: usize) -> Result<B, Error>
where
    A: TryInto<B> + Into<u64> + Copy
{ unreachable!() 

}
