use super::*;
use ff::PrimeField;
use midnight_proofs::circuit::{Region, Value};
use midnight_proofs::plonk::{Advice, Column, Error};
use midnight_proofs::utils::rational::Rational;

/// The inner type of AssignedBit. A wrapper around `bool`
#[derive(Copy, Clone, Debug)]
struct Bit(bool);

impl Bit {
    /// Creates a new [Bit] element. When the byte is created, it is constrained to be in the
    /// range [0, 1] and its internal member is a boolean.
    fn new_from_field<F: PrimeField>(field: F) -> Self { unreachable!() 





}
}

/// Allows us to call the .assign_advice() method of the region with a Bit as its value
impl<F: PrimeField> From<&Bit> for Rational<F> {
    fn from(value: &Bit) -> Self { unreachable!() 

}
}

/// This wrapper type on `AssignedNative<F>` is designed to enforce type safety
/// on assigned bits. It is used in the addition chip to enforce that the
/// carry value is 0 or 1
#[must_use]
pub(crate) struct AssignedBit<F: PrimeField>(#[allow(dead_code)] AssignedCell<Bit, F>);

impl<F: PrimeField> AssignedBit<F> {
    



















}

#[cfg(test)]
use midnight_proofs::circuit::Cell;
#[cfg(test)]
impl<F: PrimeField> AssignedBit<F> {
    pub(crate) fn cell(&self) -> Cell {
        self.0.cell()
    }
}
