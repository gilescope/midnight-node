use serde_json::{json, Value};

use crate::data::PlutusDataJson;

#[derive(Clone, Debug)]
pub struct ByteString {
    pub bytes: String,
}

impl ByteString {
    pub fn new(bytes: &str) -> Self { unreachable!() 



}
}

impl PlutusDataJson for ByteString {
    fn to_json(&self) -> Value { unreachable!() 

}
}

pub fn byte_string(bytes: &str) -> Value { unreachable!() 

}

pub fn builtin_byte_string(bytes: &str) -> Value { unreachable!() 

}

pub type ByteArray = ByteString;

pub type ScriptHash = ByteString;

pub type PolicyId = ByteString;

pub type AssetName = ByteString;

pub type PubKeyHash = ByteString;

pub type VerificationKeyHash = ByteString;
