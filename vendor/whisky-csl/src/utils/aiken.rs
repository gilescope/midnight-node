use cardano_serialization_lib::{self as csl};

use whisky_common::*;

pub fn apply_double_cbor_encoding(script: &str) -> Result<String, WError> {
    let bytes: Vec<u8> = hex_to_bytes(script).unwrap();

    let single_encoded_script = csl::PlutusScript::from_bytes(bytes.clone()).map_err(
        WError::from_err("apply_double_cbor_encoding - invalid script bytes"),
    )?;

    match csl::PlutusScript::from_bytes(single_encoded_script.bytes()) {
        Ok(_) => Ok(script.to_string()),
        Err(_) => {
            let bytes = csl::PlutusScript::new(bytes).to_bytes();
            let new_script = bytes_to_hex(&bytes);
            Ok(new_script)
        }
    }
}

pub fn apply_params_to_script(
    plutus_script: &str,
    params_to_apply: &[&str],
    param_type: BuilderDataType,
) -> Result<String, WError> { unreachable!() 




















}

pub fn apply_params_to_plutus_script(
    params: &csl::PlutusList,
    plutus_script: csl::PlutusScript,
) -> Result<csl::PlutusScript, WError> { unreachable!() 





}
