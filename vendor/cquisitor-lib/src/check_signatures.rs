use cardano_serialization_lib::{
    AuxiliaryData, Ed25519Signature, GeneralTransactionMetadata, Int, PublicKey,
    TransactionHash, TransactionMetadatum, TransactionWitnessSet, BigNum, FixedBlock,
    FixedTransactionBody, FixedTransaction,
};
use cryptoxide::hashing::blake2b_256;
use hex;
use serde::{Deserialize, Serialize};
use crate::bingen::wasm_bindgen;
use crate::js_error::JsError;
use crate::js_value::{from_serde_json_value, JsValue};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResult {
    pub valid: bool,
    pub tx_hash: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(rename = "invalidCatalystWitnesses")]
    pub invalid_catalyst_witnesses: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(rename = "invalidVkeyWitnesses")]
    pub invalid_vkey_witnesses: Vec<String>,
}

impl CheckResult {
    pub fn valid(tx_hash: &str) -> Self { unreachable!() 






}

    pub fn invalid(
        tx_hash: &str,
        invalid_catalyst: Vec<String>,
        invalid_vkeys: Vec<String>,
    ) -> Self { unreachable!() 






}
}

fn from_hex_string(hex_str: &str) -> Result<Vec<u8>, String> { unreachable!() 

}


pub fn check_tx_signature(
    tx_hash: &str,
    pub_key_hex: &str,
    signature_hex: &str,
) -> Result<CheckResult, String> { unreachable!() 
















}

#[wasm_bindgen]
pub fn check_block_or_tx_signatures(hex_str: &str) -> Result<JsValue, JsError> {
    if let Ok(block) = decode_block_from_hex(hex_str) {
        let results = check_block_txs_signatures_internal(&block)
            .map_err(|e| JsError::new(&e))?;

        for r in &results {
            if !r.valid {
                return to_js_value(r).map_err(|e| JsError::new(&e));
            }
        }
        let res = CheckResult::valid("All block txs are valid");
        return to_js_value(&res).map_err(|e| JsError::new(&e));
    }

    if let Ok(tx) = decode_transaction_from_hex(hex_str) {
        let result = check_tx_signatures_internal(&tx);
        return to_js_value(&result).map_err(|e| JsError::new(&e));
    }

    Err(JsError::new("cannot parse block or transaction from given hex"))
}

fn decode_block_from_hex(hex_str: &str) -> Result<FixedBlock, String> { unreachable!() 



}

fn decode_transaction_from_hex(hex_str: &str) -> Result<FixedTransaction, String> { unreachable!() 


}

pub fn check_tx_signatures(tx_hex: &str) -> Result<CheckResult, String> { unreachable!() 




}

fn check_tx_signatures_internal(tx: &FixedTransaction) -> CheckResult { unreachable!() 





}

pub fn check_block_txs_signatures(block_hex: &str) -> Result<Vec<CheckResult>, String> { unreachable!() 


}

fn check_block_txs_signatures_internal(block: &FixedBlock) -> Result<Vec<CheckResult>, String> { unreachable!() 








}

fn extract_transactions_from_block(
    block: &FixedBlock,
) -> Result<Vec<(FixedTransactionBody, TransactionWitnessSet, Option<AuxiliaryData>)>, String> { unreachable!() 











}

fn check_body_signatures(
    tx_hash: &TransactionHash,
    auxiliary_data: &Option<AuxiliaryData>,
    witness_set: &TransactionWitnessSet,
) -> CheckResult { unreachable!() 




















}

#[derive(Debug, Clone)]
struct PubKeySignature {
    pub pub_key: PublicKey,
    pub signature: Ed25519Signature,
}

/// Read the stake key and signature from Catalyst registration metadata, if present.
fn get_catalyst_witnesses(aux_data_opt: &Option<AuxiliaryData>) -> Vec<PubKeySignature> { unreachable!() 











































}

fn get_catalyst_registration_hash(aux_data_opt: &Option<AuxiliaryData>) -> Option<Vec<u8>> { unreachable!() 





















}

fn extract_map_bytes(
    meta_datum: &TransactionMetadatum,
    int_key: i32,
) -> Result<Vec<u8>, String> { unreachable!() 





}

fn get_vkey_witnesses(
    witness_set: &TransactionWitnessSet,
) -> Vec<PubKeySignature> { unreachable!() 












}

fn validate_bytes_signature(
    bytes_to_verify_opt: &Option<Vec<u8>>,
    witnesses: &Vec<PubKeySignature>,
) -> Vec<PubKeySignature> { unreachable!() 

















}

fn witnesses_list_to_signatures_list(
    witnesses: &Vec<PubKeySignature>,
) -> Vec<String> { unreachable!() 




}

fn to_js_value(check: &CheckResult) -> Result<JsValue, String> { unreachable!() 


}