use super::*;
use ff::PrimeField;
use midnight_proofs::circuit::{AssignedCell, Cell, Region, Value};
use midnight_proofs::plonk::{Advice, Column, Error};
use midnight_proofs::utils::rational::Rational;
use std::ops::{BitXor, Sub};

/// The inner type of AssignedBlake2bWord. A wrapper around `u64`
#[derive(Copy, Clone, Debug)]
pub(crate) struct Blake2bWord(pub u64);

impl Blake2bWord {
    










    


}

impl BitXor for Blake2bWord {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self::Output { unreachable!() 

}
}

impl Sub for Blake2bWord {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output { unreachable!() 

}
}

impl From<u64> for Blake2bWord {
    /// An u64 has a trivial conversion into a [Blake2bWord]
    fn from(value: u64) -> Self { unreachable!() 

}
}

impl<F: PrimeField> From<AssignedCell<Blake2bWord, F>> for AssignedBlake2bWord<F> {
    fn from(value: AssignedCell<Blake2bWord, F>) -> Self { unreachable!() 

}
}

/// Allows us to call the .assign_advice() method of the region with an Blake2bWord as its value
impl<F: PrimeField> From<&Blake2bWord> for Rational<F> {
    fn from(value: &Blake2bWord) -> Self { unreachable!() 

}
}

/// This wrapper type on `AssignedCell<Blake2bWord, F>` is designed to enforce type safety
/// on assigned Blake2bWords. It prevents the user from creating an [AssignedWord]
/// without using the designated entry points, which guarantee (with constraints) that the
/// assigned value is indeed in the range [0, 2^64 - 1].
#[derive(Clone, Debug)]
pub(crate) struct AssignedBlake2bWord<F: PrimeField>(AssignedCell<Blake2bWord, F>);

impl<F: PrimeField> AssignedBlake2bWord<F> {
    











    













    


















    










    pub(crate) fn value(&self) -> Value<Blake2bWord> { unreachable!() 

}

    pub(crate) fn cell(&self) -> Cell { unreachable!() 

}
}
