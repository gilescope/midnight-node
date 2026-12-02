use std::ops::BitXor;
use ff::PrimeField;
use midnight_proofs::circuit::{Cell, Region, Value};
use midnight_proofs::plonk::{Advice, Column, Error};
use midnight_proofs::utils::rational::Rational;
use super::*;

/// The inner type of AssignedByte. A wrapper around `u8`
#[derive(Copy, Clone, Debug)]
pub struct Byte(pub u8);

impl Byte {
    







}

impl BitXor for Byte {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self::Output { unreachable!() 

}
}

/// Allows us to call the .assign_advice() method of the region with a Byte as its value
impl<F: PrimeField> From<&Byte> for Rational<F> {
    fn from(value: &Byte) -> Self { unreachable!() 

}
}

/// This wrapper type on `AssignedCell<Byte, F>` is designed to enforce type safety
/// on assigned bytes. It prevents the user from creating an `AssignedByte`
/// without using the designated entry points, which guarantee (with
/// constraints) that the assigned value is indeed in the range [0, 256).
#[derive(Clone, Debug)]
pub struct AssignedByte<F: PrimeField>(AssignedCell<Byte, F>);

impl<F: PrimeField> AssignedByte<F> {
    






















    




















    












    /// Gets the inner cell of an assigned byte.
    pub fn cell(&self) -> Cell { unreachable!() 

}

    /// Gets the inner value of an assigned byte.
    pub fn value(&self) -> Value<Byte> { unreachable!() 

}
}

impl<F: PrimeField> From<AssignedByte<F>> for AssignedCell<Byte, F> {
    fn from(value: AssignedByte<F>) -> Self { unreachable!() 

}
}
