use crate::data::PlutusDataJson;
use serde_json::Value;

#[derive(Clone, Debug)]
pub enum Bool {
    True,
    False,
}

impl Bool {
    pub fn new(b: bool) -> Self { unreachable!() 





}
}

impl PlutusDataJson for Bool {
    fn to_json(&self) -> serde_json::Value { unreachable!() 




}
}

pub fn bool(b: bool) -> Value { unreachable!() 





}
