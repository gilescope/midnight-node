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
    /// Creates a new [Blake2bWord] element. When the Blake2bWord is created, it is constrained to be in the
    /// range [0, 2^64 - 1].
    pub(crate) fn new_from_field<F: PrimeField>(field: F) -> Self { unreachable!() 






}

    pub(crate) fn to_le_bytes(self) -> [u8; 8] { unreachable!() 

}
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
    /// Method that copies an [AssignedBlake2bWord] in the trace into another cell.
    pub(crate) fn copy_advice_word(
        &self,
        region: &mut Region<'_, F>,
        column: Column<Advice>,
        offset: usize,
        annotation: &str,
    ) -> Result<Self, Error> { unreachable!() 


}

    /// Method that assigns a fixed word in the trace. It's safe to use because it's a constant,
    /// therefore it's constrained to a fixed value known by everyone.
    pub(crate) fn assign_fixed_word(
        region: &mut Region<'_, F>,
        annotation: &str,
        column: Column<Advice>,
        offset: usize,
        word_value: Blake2bWord,
    ) -> Result<Self, Error> { unreachable!() 



}

    /// Given a value that contains a field element, this method converts it into a Blake2bWord and
    /// assigns the value into a cell. The word is range-checked both in circuit-building
    /// time (synthesize) and constrained in the circuit. The idea is that only the base operations
    /// can create an [AssignedBlake2bWord] from a Field value, since they're responsible to
    /// activate the constraints over the cells in the trace. In this case, the [Decompose8] gate
    /// is the responsible to create them.
    pub(crate) fn assign_advice_word_from_field(
        region: &mut Region<'_, F>,
        annotation: &str,
        column: Column<Advice>,
        offset: usize,
        value: Value<F>,
    ) -> Result<Self, Error> { unreachable!() 




}

    /// Given a value that contains a Blake2bWord, this method assigns the value into a cell
    pub(crate) fn assign_advice_word(
        region: &mut Region<'_, F>,
        annotation: &str,
        column: Column<Advice>,
        offset: usize,
        word_value: Value<Blake2bWord>,
    ) -> Result<Self, Error> { unreachable!() 

}

    pub(crate) fn value(&self) -> Value<Blake2bWord> { unreachable!() 

}

    pub(crate) fn cell(&self) -> Cell { unreachable!() 

}
}
