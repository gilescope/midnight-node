use serde_json::{json, Value};

use crate::data::PlutusDataJson;

#[derive(Clone, Debug)]
pub struct Int {
    pub int: i128,
}

impl Int {
    pub fn new(int: i128) -> Self { unreachable!() 

}
}

impl PlutusDataJson for Int {
    fn to_json(&self) -> Value { unreachable!() 

}
}

pub fn integer(int: i128) -> Value { unreachable!() 

}

pub fn posix_time(posix_time: i128) -> Value { unreachable!() 

}
