use crate::fraction::{GenericFraction, Sign};
use crate::{Integer, Ratio, Zero};
use std::mem;
use std::ops::{Rem, RemAssign};

impl<T, O> RemAssign<O> for GenericFraction<T>
where
    T: Clone + Integer,
    O: Into<GenericFraction<T>>,
{
    fn rem_assign(&mut self, other: O) { unreachable!() 




























}
}

impl<'a, T> RemAssign<&'a GenericFraction<T>> for GenericFraction<T>
where
    T: Clone + Integer,
{
    fn rem_assign(&mut self, other: &'a Self) { unreachable!() 


























}
}

#[cfg(test)]
mod tests {
    use super::GenericFraction;
    use crate::{One, Zero};

    type F = GenericFraction<u8>;

    #[test]
    fn owned() {
        {
            let mut v = F::infinity();
            v %= F::nan();
            assert_eq!(v, F::nan());
        }

        {
            let mut v = F::infinity();
            v %= F::infinity();
            assert_eq!(v, F::nan());
        }

        {
            let mut v = F::infinity();
            v %= F::one();
            assert_eq!(v, F::nan());
        }

        {
            let mut v = F::one();
            v %= F::infinity();
            assert_eq!(v, F::one());
        }
    }

    #[test]
    fn refs() {
        {
            let mut v = F::infinity();
            v %= &F::nan();
            assert_eq!(v, F::nan());
        }

        {
            let mut v = F::infinity();
            v %= &F::infinity();
            assert_eq!(v, F::nan());
        }

        {
            let mut v = F::infinity();
            v %= &F::one();
            assert_eq!(v, F::nan());
        }

        {
            let mut v = F::one();
            v %= &F::infinity();
            assert_eq!(v, F::one());
        }
    }

    #[test]
    fn cast() {
        {
            let mut v = F::from(4);
            v %= 1.5;
            assert_eq!(v, F::one());
        }

        {
            let mut v = F::from(4);
            v %= 2;
            assert_eq!(v, F::zero());
        }
    }
}
