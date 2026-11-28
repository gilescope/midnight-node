use serde_json::{json, Value};

use crate::data::{ByteString, Constr0, Constr1, PlutusDataJson};
use whisky_macros::ImplConstr;

use super::{byte_string, constr0, constr1};

#[derive(Clone, Debug)]
pub enum Credential {
    VerificationKey(VerificationKey),
    Script(Script),
}

impl Credential {
    pub fn new((hash, is_script): (&str, bool)) -> Self { unreachable!() 





}
}

#[derive(Clone, Debug, ImplConstr)]
pub struct VerificationKey(pub Constr0<ByteString>);

#[derive(Clone, Debug, ImplConstr)]
pub struct Script(pub Constr1<ByteString>);

impl PlutusDataJson for Credential {
    fn to_json(&self) -> Value { unreachable!() 




}
}

#[derive(Clone, Debug)]
pub struct Address {
    pub payment_key_hash: String,
    pub stake_credential: Option<String>,
    pub is_script_payment_key: bool,
    pub is_script_stake_key: bool,
}

impl Address {
    pub fn new(
        payment_key_hash: &str,
        stake_credential: Option<&str>,
        is_script_payment_key: bool,
        is_script_stake_key: bool,
    ) -> Self { unreachable!() 






}
}

impl PlutusDataJson for Address {
    fn to_json(&self) -> Value { unreachable!() 













}

    fn to_json_string(&self) -> String { unreachable!() 

}

    fn to_constr_field(&self) -> Vec<serde_json::Value> { unreachable!() 

}
}

pub fn payment_pub_key_hash(pub_key_hash: &str) -> Value { unreachable!() 

}

pub fn pub_key_hash(pub_key_hash: &str) -> Value { unreachable!() 

}

pub fn maybe_staking_hash(stake_credential: &str, is_script_stake_key: bool) -> Value { unreachable!() 











}

pub fn pub_key_address(
    bytes: &str,
    stake_credential: Option<&str>,
    is_script_stake_key: bool,
) -> Value { unreachable!() 




}

pub fn script_address(
    bytes: &str,
    stake_credential: Option<&str>,
    is_script_stake_key: bool,
) -> Value { unreachable!() 




}
