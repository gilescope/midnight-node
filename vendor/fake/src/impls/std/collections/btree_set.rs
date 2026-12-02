use crate::{Dummy, Fake, Faker};
use rand::Rng;
use std::collections::BTreeSet;

impl<T> Dummy<Faker> for BTreeSet<T>
where
    T: Dummy<Faker> + Ord,
{
    fn dummy_with_rng<R: Rng + ?Sized>(config: &Faker, rng: &mut R) -> Self { unreachable!() 






}
}
