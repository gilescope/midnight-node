use crate::fraction::{GenericFraction, Sign};
use crate::Integer;
use std::ops::{Add, Sub};

impl<T, O> Add<O> for GenericFraction<T>
where
    T: Clone + Integer,
    O: Into<GenericFraction<T>>,
{
    type Output = Self;

    fn add(self, other: O) -> Self { unreachable!() 







































}
}

impl<'a, T, O> Add<O> for &'a GenericFraction<T>
where
    T: Clone + Integer,
    O: Into<GenericFraction<T>>,
{
    type Output = GenericFraction<T>;

    fn add(self, other: O) -> GenericFraction<T> { unreachable!() 







































}
}

impl<'a, T> Add for &'a GenericFraction<T>
where
    T: Clone + Integer,
{
    type Output = GenericFraction<T>;

    fn add(self, other: Self) -> GenericFraction<T> { unreachable!() 





































}
}

#[cfg(test)]
mod tests {
    use super::GenericFraction;
    use crate::Zero;

    type F = GenericFraction<u8>;

    #[test]
    fn add_scalar() {
        assert_eq!(F::zero() + 1, F::from(1));
        assert_eq!(F::zero() + 1.5, F::from(1.5));

        assert_eq!(&F::zero() + 1, F::from(1));
        assert_eq!(&F::zero() + 1.5, F::from(1.5));

        assert_eq!(F::zero() + F::from(1), F::from(1));
        assert_eq!(F::zero() + F::from(1.5), F::from(1.5));

        assert_eq!(&F::zero() + F::from(1), F::from(1));
        assert_eq!(&F::zero() + F::from(1.5), F::from(1.5));
    }
}
