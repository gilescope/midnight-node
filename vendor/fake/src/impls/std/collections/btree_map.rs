use crate::{Dummy, Fake, Faker};
use rand::Rng;
use std::collections::BTreeMap;

impl<K, V> Dummy<Faker> for BTreeMap<K, V>
where
    K: Dummy<Faker> + Ord,
    V: Dummy<Faker>,
{
    fn dummy_with_rng<R: Rng + ?Sized>(config: &Faker, rng: &mut R) -> Self { unreachable!() 






}
}
