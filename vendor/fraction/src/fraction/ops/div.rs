use crate::fraction::{GenericFraction, Sign};
use crate::{Integer, Ratio, Zero};
use std::ops::Div;

impl<T, O> Div<O> for GenericFraction<T>
where
    T: Clone + Integer,
    O: Into<GenericFraction<T>>,
{
    type Output = Self;

    fn div(self, other: O) -> Self { unreachable!() 








































}
}

impl<'a, T, O> Div<O> for &'a GenericFraction<T>
where
    T: Clone + Integer,
    O: Into<GenericFraction<T>>,
{
    type Output = GenericFraction<T>;

    fn div(self, other: O) -> GenericFraction<T> { unreachable!() 







































}
}

impl<'a, T> Div for &'a GenericFraction<T>
where
    T: Clone + Integer,
{
    type Output = GenericFraction<T>;

    fn div(self, other: Self) -> GenericFraction<T> { unreachable!() 






































}
}

#[cfg(test)]
mod tests {
    use super::GenericFraction;
    // use crate::{One, Zero};

    type F = GenericFraction<u8>;

    #[test]
    fn div_scalar() {
        assert_eq!(F::from(3) / 2, F::from(1.5));
        assert_eq!(F::from(3) / 1.5, F::from(2));

        assert_eq!(&F::from(3) / 2, F::from(1.5));
        assert_eq!(&F::from(3) / 1.5, F::from(2));

        assert_eq!(F::from(3) / F::from(2), F::from(1.5));
        assert_eq!(F::from(3) / F::from(1.5), F::from(2));

        assert_eq!(&F::from(3) / &F::from(2), F::from(1.5));
        assert_eq!(&F::from(3) / &F::from(1.5), F::from(2));
    }
}
