use cardano_serialization_lib as csl;

use crate::validators::common::{LocalCredential, NetworkType};

pub fn string_to_csl_address(address_str: &String) -> Result<csl::Address, String> { unreachable!() 










}

pub fn csl_tx_input_to_string(tx_input: &csl::TransactionInput) -> String { unreachable!() 

}

pub fn credential_to_bech32_reward_address(credential: &csl::Credential, network_type: &NetworkType) -> String { unreachable!() 







}

pub fn csl_credential_to_local_credential(credential: &csl::Credential) -> LocalCredential { unreachable!() 
















}

pub fn normalize_script_ref(
    script_ref: &String,
) -> Result<csl::ScriptRef, String> { unreachable!() 






















}

pub fn normalize_script_ref_raw(
    script_ref: &String,
) -> Result<Vec<u8>, String> { unreachable!() 

}