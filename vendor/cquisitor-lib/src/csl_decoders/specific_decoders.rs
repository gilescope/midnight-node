use crate::csl_decoders::params::PlutusDataSchema;
use cardano_serialization_lib as csl;
use cardano_serialization_lib::chain_core::property::FromStr;
use cardano_serialization_lib::legacy_address::ExtendedAddr;
use cardano_serialization_lib::{AddressKind, ByronAddress, RewardAddress};
use serde_json::Value;
use crate::js_value::JsValue;
use crate::js_value::from_serde_json_value;
use crate::plutus::plutus_script_normalizer::{normalize_plutus_script, OutputEncoding};

pub fn decode_address(input: &str, is_hex: bool, is_bech32: bool, is_base58: bool) -> Result<JsValue, String> { unreachable!() 


}

pub fn decode_transaction(input: &str, is_hex: bool, _is_bech32: bool, _is_base58: bool) -> Result<JsValue, String> { unreachable!() 














}

pub fn decode_address_internal(input: &str, is_hex: bool, is_bech32: bool, is_base58: bool) -> Result<csl::Address, String> { unreachable!() 



















}

pub fn format_address(address: csl::Address) -> Result<JsValue, String> { unreachable!() 































}

pub fn format_pointer_address(address: csl::PointerAddress) -> Result<Value, String> { unreachable!() 












}

pub fn format_reward_address(address: RewardAddress) -> Result<Value, String> { unreachable!() 





}

pub fn format_base_address(address: csl::BaseAddress) -> Result<Value, String> { unreachable!() 






}

pub fn format_enterprise_address(address: csl::EnterpriseAddress) -> Result<Value, String> { unreachable!() 





}

pub fn format_credential(cred: csl::Credential) -> Result<Value, String> { unreachable!() 















}

pub fn credential_kind_to_string(kind: csl::CredKind) -> String { unreachable!() 




}

pub fn address_kind_to_string(kind: AddressKind) -> String { unreachable!() 








}

pub fn format_byron_address(byron_address: ByronAddress) -> Result<Value, String> { unreachable!() 








}

pub fn map_byron_address_type(addr: &ExtendedAddr) -> String { unreachable!() 

}

pub fn map_byron_derivation_path(addr: &ExtendedAddr) -> String { unreachable!() 




}

fn vec_to_string(vec: &Vec<u8>) -> String { unreachable!() 









}

fn decode_byron_addr_internal(input: &str, is_hex: bool, _is_bech32: bool, is_base58: bool) -> Result<ByronAddress, String> { unreachable!() 













}

pub fn decode_native_script(input: &str, is_hex: bool, _is_bech32: bool, _is_base58: bool) -> Result<JsValue, String> { unreachable!() 















}

pub fn decode_plutus_script(input: &str, version: Option<i32>, is_hex: bool, _is_bech32: bool, _is_base58: bool) -> Result<JsValue, String> { unreachable!() 





































}

pub fn decode_plutus_data(
    input: &str,
    schema: Option<PlutusDataSchema>,
    is_hex: bool,
    _is_bech32: bool,
    _is_base58: bool
) -> Result<JsValue, String> { unreachable!() 














}

pub fn map_schema(schema: Option<PlutusDataSchema>) -> csl::PlutusDatumSchema { unreachable!() 





}
