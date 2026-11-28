use std::collections::HashMap;
use std::iter::FromIterator;

use serde_json::{json, Value};

use crate::data::PlutusDataJson;

#[derive(Clone, Debug)]
pub struct Map<K, V>
where
    K: Clone + PlutusDataJson,
    V: Clone + PlutusDataJson,
{
    pub map: Vec<(K, V)>,
}

impl<K, V> Map<K, V>
where
    K: Clone + PlutusDataJson,
    V: Clone + PlutusDataJson,
{
    pub fn new(map_items: &[(K, V)]) -> Self { unreachable!() 



}

    pub fn from_map(hash_map: HashMap<K, V>) -> Self { unreachable!() 



}

    pub fn insert(&mut self, key: K, value: V) { unreachable!() 

}
}

// Implement FromIterator for Map to allow .collect() to work
impl<K, V> FromIterator<(K, V)> for Map<K, V>
where
    K: Clone + PlutusDataJson,
    V: Clone + PlutusDataJson,
{
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self { unreachable!() 





}
}

impl<K, V> PlutusDataJson for Map<K, V>
where
    K: Clone + PlutusDataJson,
    V: Clone + PlutusDataJson,
{
    fn to_json(&self) -> Value { unreachable!() 






}
}

pub fn pairs<K: Into<Value>, V: Into<Value>>(items_map: Vec<(K, V)>) -> Value { unreachable!() 





}

pub fn assoc_map<K: Into<Value>, V: Into<Value>>(items_map: Vec<(K, V)>) -> Value { unreachable!() 

}
