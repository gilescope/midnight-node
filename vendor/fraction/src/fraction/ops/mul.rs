use crate::fraction::{GenericFraction, Sign};
use crate::{Integer, Zero};
use std::ops::Mul;

impl<T, O> Mul<O> for GenericFraction<T>
where
    T: Clone + Integer,
    O: Into<GenericFraction<T>>,
{
    type Output = Self;

    fn mul(self, other: O) -> Self { unreachable!() 













































}
}

impl<'a, T, O> Mul<O> for &'a GenericFraction<T>
where
    T: Clone + Integer,
    O: Into<GenericFraction<T>>,
{
    type Output = GenericFraction<T>;

    fn mul(self, other: O) -> GenericFraction<T> { unreachable!() 














































}
}

impl<'a, T> Mul for &'a GenericFraction<T>
where
    T: Clone + Integer,
{
    type Output = GenericFraction<T>;

    fn mul(self, other: Self) -> GenericFraction<T> { unreachable!() 












































}
}

#[cfg(test)]
mod tests {
    use super::GenericFraction;

    type F = GenericFraction<u8>;

    #[test]
    fn mul_scalar() {
        assert_eq!(F::from(1.5) * 2, F::from(3));
        assert_eq!(F::from(2) * 1.5, F::from(3));

        assert_eq!(&F::from(1.5) * 2, F::from(3));
        assert_eq!(&F::from(2) * 1.5, F::from(3));

        assert_eq!(F::from(1.5) * F::from(2), F::from(3));
        assert_eq!(F::from(2) * F::from(1.5), F::from(3));

        assert_eq!(&F::from(1.5) * &F::from(2), F::from(3));
        assert_eq!(&F::from(2) * &F::from(1.5), F::from(3));
    }
}
