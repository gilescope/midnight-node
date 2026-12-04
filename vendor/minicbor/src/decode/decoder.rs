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



    /// Decode a CBOR tag.
    pub fn tag(&mut self) -> Result<Tag, Error> { unreachable!() 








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


    /// Get the byte at the current position.
    fn current(&self) -> Result<u8, Error> { unreachable!() 




}

    /// Consume and return the byte at the current position.
    fn read(&mut self) -> Result<u8, Error> { unreachable!() 





}

    /// Peek to the next byte.
    fn peek(&self) -> Result<u8, Error> { unreachable!() 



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


