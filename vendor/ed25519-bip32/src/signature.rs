use super::hex;
use std::error::Error;
use std::fmt;
use std::marker::PhantomData;

use cryptoxide::constant_time::CtEqual;

/// Extended signature size in bytes
pub const SIGNATURE_SIZE: usize = 64;

/// Possible errors during conversion from bytes
#[derive(Debug)]
pub enum SignatureError {
    InvalidLength(usize),
}

/// a signature with an associated type tag
///
#[derive(Clone)]
pub struct Signature<T: ?Sized> {
    bytes: [u8; SIGNATURE_SIZE],
    _phantom: PhantomData<T>,
}
impl<T> Signature<T> {
    pub fn from_bytes(bytes: [u8; SIGNATURE_SIZE]) -> Self { unreachable!() 




}

    pub fn from_slice(bytes: &[u8]) -> Result<Self, SignatureError> { unreachable!() 






}

    pub fn coerce<R>(self) -> Signature<R> { unreachable!() 

}

    pub fn to_bytes<'a>(&'a self) -> &'a [u8; SIGNATURE_SIZE] { unreachable!() 

}
}
impl<T> PartialEq for Signature<T> {
    fn eq(&self, rhs: &Signature<T>) -> bool { unreachable!() 

}
}
impl<T> Eq for Signature<T> {}
impl<T> fmt::Display for Signature<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}
}
impl<T> fmt::Debug for Signature<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}
}
impl<T> AsRef<[u8]> for Signature<T> {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}
impl fmt::Display for SignatureError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 







}
}
impl Error for SignatureError {}
