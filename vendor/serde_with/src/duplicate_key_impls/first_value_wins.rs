use crate::prelude::*;

pub trait DuplicateInsertsFirstWinsMap<K, V> {
    fn new(size_hint: Option<usize>) -> Self;

    /// Insert the value into the map, if there is not already an existing value
    fn insert(&mut self, key: K, value: V);
}

#[cfg(feature = "std")]
impl<K, V, S> DuplicateInsertsFirstWinsMap<K, V> for HashMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher + Default,
{
    #[inline]
    fn new(size_hint: Option<usize>) -> Self { unreachable!() 




}

    #[inline]
    fn insert(&mut self, key: K, value: V) { unreachable!() 









}
}

#[cfg(feature = "hashbrown_0_14")]
impl<K, V, S> DuplicateInsertsFirstWinsMap<K, V> for hashbrown_0_14::HashMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher + Default,
{
    #[inline]
    fn new(size_hint: Option<usize>) -> Self { unreachable!() 




}

    #[inline]
    fn insert(&mut self, key: K, value: V) { unreachable!() 









}
}

#[cfg(feature = "hashbrown_0_15")]
impl<K, V, S> DuplicateInsertsFirstWinsMap<K, V> for hashbrown_0_15::HashMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher + Default,
{
    #[inline]
    fn new(size_hint: Option<usize>) -> Self { unreachable!() 




}

    #[inline]
    fn insert(&mut self, key: K, value: V) { unreachable!() 









}
}

#[cfg(feature = "hashbrown_0_16")]
impl<K, V, S> DuplicateInsertsFirstWinsMap<K, V> for hashbrown_0_16::HashMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher + Default,
{
    #[inline]
    fn new(size_hint: Option<usize>) -> Self { unreachable!() 




}

    #[inline]
    fn insert(&mut self, key: K, value: V) { unreachable!() 









}
}

#[cfg(feature = "hashbrown_0_17")]
impl<K, V, S> DuplicateInsertsFirstWinsMap<K, V> for hashbrown_0_17::HashMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher + Default,
{
    #[inline]
    fn new(size_hint: Option<usize>) -> Self { unreachable!() 




}

    #[inline]
    fn insert(&mut self, key: K, value: V) { unreachable!() 









}
}

#[cfg(feature = "indexmap_1")]
impl<K, V, S> DuplicateInsertsFirstWinsMap<K, V> for indexmap_1::IndexMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher + Default,
{
    #[inline]
    fn new(size_hint: Option<usize>) -> Self { unreachable!() 




}

    #[inline]
    fn insert(&mut self, key: K, value: V) { unreachable!() 









}
}

#[cfg(feature = "indexmap_2")]
impl<K, V, S> DuplicateInsertsFirstWinsMap<K, V> for indexmap_2::IndexMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher + Default,
{
    #[inline]
    fn new(size_hint: Option<usize>) -> Self { unreachable!() 




}

    #[inline]
    fn insert(&mut self, key: K, value: V) { unreachable!() 









}
}

impl<K, V> DuplicateInsertsFirstWinsMap<K, V> for BTreeMap<K, V>
where
    K: Ord,
{
    #[inline]
    fn new(_size_hint: Option<usize>) -> Self { unreachable!() 

}

    #[inline]
    fn insert(&mut self, key: K, value: V) { unreachable!() 









}
}
