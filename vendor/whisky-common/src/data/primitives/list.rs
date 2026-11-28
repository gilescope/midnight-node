use serde_json::{json, Value};

use crate::data::PlutusDataJson;

#[derive(Clone, Debug)]
pub struct List<T>
where
    T: Clone + PlutusDataJson,
{
    pub items: Vec<T>,
}

impl<T> List<T>
where
    T: Clone + PlutusDataJson,
{
    pub fn new(items: &[T]) -> Self { unreachable!() 



}
}

impl<T> PlutusDataJson for List<T>
where
    T: Clone + PlutusDataJson,
{
    fn to_json(&self) -> Value { unreachable!() 






}
}

pub fn list<T: Into<Value>>(p_list: Vec<T>) -> Value { unreachable!() 


}
