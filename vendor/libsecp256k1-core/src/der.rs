use core::{
    convert::{AsMut, AsRef},
    mem,
};

use crate::{error::Error, scalar::Scalar};

pub struct SignatureArray([u8; 6 + 33 + 33], usize);

impl SignatureArray {
    pub fn new(size: usize) -> Self { unreachable!() 

}

    pub fn len(&self) -> usize { unreachable!() 

}

    pub fn is_empty(&self) -> bool { unreachable!() 

}
}

impl AsRef<[u8]> for SignatureArray {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl AsMut<[u8]> for SignatureArray {
    fn as_mut(&mut self) -> &mut [u8] { unreachable!() 

}
}

pub struct Decoder<'a>(&'a [u8], usize);

impl<'a> Decoder<'a> {
    pub fn new(arr: &'a [u8]) -> Self { unreachable!() 

}


    pub fn read(&mut self) -> Result<u8, Error> { unreachable!() 







}

    pub fn peek(&self, forward: usize) -> Result<u8, Error> { unreachable!() 






}


    pub fn skip(&mut self, len: usize) -> Result<(), Error> { unreachable!() 






}






}
