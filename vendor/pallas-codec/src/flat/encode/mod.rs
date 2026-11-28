mod encoder;
mod error;

use crate::flat::filler::Filler;

#[cfg(feature = "num-bigint")]
use num_bigint::BigInt;

pub use encoder::Encoder;
pub use error::Error;

pub trait Encode {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error>;
}

impl Encode for bool {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for u8 {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

#[cfg(feature = "num-bigint")]
impl Encode for BigInt {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for isize {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for usize {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for char {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for &str {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for String {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for Vec<u8> {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for &[u8] {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl<T: Encode> Encode for Box<T> {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}

impl Encode for Filler {
    fn encode(&self, e: &mut Encoder) -> Result<(), Error> { unreachable!() 



}
}
