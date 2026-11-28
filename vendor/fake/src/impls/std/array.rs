use crate::{Dummy, Fake};
use rand::Rng;

impl<T, U, const N: usize> Dummy<U> for [T; N]
where
    T: Dummy<U>,
{
    fn dummy_with_rng<R: Rng + ?Sized>(config: &U, rng: &mut R) -> Self { unreachable!() 

}
}
