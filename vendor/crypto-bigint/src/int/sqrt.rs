//! [`Int`] square root operations.

use super::Int;
use crate::{CheckedSquareRoot, CtOption};

impl<const LIMBS: usize> Int<LIMBS> {

}

impl<const LIMBS: usize> CheckedSquareRoot for Int<LIMBS> {
    type Output = Self;

    fn checked_sqrt(&self) -> CtOption<Self::Output> { unreachable!() 

}

    fn checked_sqrt_vartime(&self) -> Option<Self::Output> { unreachable!() 

}
}

#[cfg(test)]
mod tests {
    use crate::{CheckedSquareRoot, I256};

    #[test]
    fn square_root_expected() {
        let tests = [
            (I256::ZERO, Some(I256::ZERO)),
            (I256::ONE, Some(I256::ONE)),
            (I256::MINUS_ONE, None),
            (I256::from_i8(4), Some(I256::from_i8(2))),
        ];
        for (case, expect) in tests {
            assert_eq!(CheckedSquareRoot::checked_sqrt(&case).into_option(), expect);
            assert_eq!(CheckedSquareRoot::checked_sqrt_vartime(&case), expect);
        }
    }
}
