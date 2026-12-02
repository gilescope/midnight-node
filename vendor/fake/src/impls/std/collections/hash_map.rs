use crate::{Dummy, Fake, Faker};
use rand::Rng;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};

impl<K, V, S> Dummy<Faker> for HashMap<K, V, S>
where
    K: Dummy<Faker> + Hash + Eq,
    V: Dummy<Faker>,
    S: BuildHasher + Default,
{
    fn dummy_with_rng<R: Rng + ?Sized>(config: &Faker, rng: &mut R) -> Self { unreachable!() 






}
}
