//! Utilities required for Babbage-era transaction validation.

use crate::utils::{
    add_minted_value, add_values, aux_data_from_babbage_minted_tx, compute_native_script_hash,
    compute_plutus_v1_script_hash, compute_plutus_v2_script_hash, empty_value, get_babbage_tx_size,
    get_lovelace_from_alonzo_val, get_payment_part, get_shelley_address, get_val_size_in_words,
    is_byron_address, lovelace_diff_or_fail, mk_alonzo_vk_wits_check_list, values_are_equal,
    verify_signature,
    BabbageError::*,
    BabbageProtParams, UTxOs,
    ValidationError::{self, *},
    ValidationResult,
};
use pallas_addresses::{ScriptHash, ShelleyAddress, ShelleyPaymentPart};
use pallas_codec::{
    minicbor::{encode, Encoder},
    utils::{Bytes, KeepRaw},
};
use pallas_primitives::{
    alonzo::{RedeemerPointer, RedeemerTag},
    babbage::{
        Language, Mint, MintedTransactionBody, MintedTransactionOutput, MintedTx, MintedWitnessSet,
        NativeScript, PseudoDatumOption, PseudoScript, PseudoTransactionOutput, Redeemer,
        RequiredSigners, VKeyWitness, Value,
    },
    AddrKeyhash, Hash, PlutusData, PlutusScript, PolicyId, TransactionInput,
};
use pallas_traverse::{MultiEraInput, MultiEraOutput, OriginalHash};
use std::ops::Deref;

pub fn validate_babbage_tx(
    mtx: &MintedTx,
    utxos: &UTxOs,
    prot_pps: &BabbageProtParams,
    block_slot: &u64,
    network_magic: &u32,
    network_id: &u8,
) -> ValidationResult { unreachable!() 


















}

// The set of transaction inputs is not empty.
fn check_ins_not_empty(tx_body: &MintedTransactionBody) -> ValidationResult { unreachable!() 




}

// All transaction inputs, collateral inputs and reference inputs are in the
// UTxO set.
fn check_all_ins_in_utxos(tx_body: &MintedTransactionBody, utxos: &UTxOs) -> ValidationResult { unreachable!() 


























}

// The block slot is contained in the transaction validity interval, and the
// upper bound is translatable to UTC time.
fn check_tx_validity_interval(
    tx_body: &MintedTransactionBody,
    block_slot: &u64,
) -> ValidationResult { unreachable!() 


}

// If defined, the lower bound of the validity time interval does not exceed the
// block slot.
fn check_lower_bound(tx_body: &MintedTransactionBody, block_slot: u64) -> ValidationResult { unreachable!() 










}

// If defined, the upper bound of the validity time interval is not exceeded by
// the block slot, and it is translatable to UTC time.
fn check_upper_bound(tx_body: &MintedTransactionBody, block_slot: u64) -> ValidationResult { unreachable!() 











}

fn check_fee(
    tx_body: &MintedTransactionBody,
    size: &u32,
    mtx: &MintedTx,
    utxos: &UTxOs,
    prot_pps: &BabbageProtParams,
) -> ValidationResult { unreachable!() 





}

// The fee paid by the transaction should be greater than or equal to the
// minimum fee.
fn check_min_fee(
    tx_body: &MintedTransactionBody,
    size: &u32,
    prot_pps: &BabbageProtParams,
) -> ValidationResult { unreachable!() 




}

fn presence_of_plutus_scripts(mtx: &MintedTx) -> bool { unreachable!() 










}

fn check_collaterals(
    tx_body: &MintedTransactionBody,
    utxos: &UTxOs,
    prot_pps: &BabbageProtParams,
) -> ValidationResult { unreachable!() 







}

// The set of collateral inputs is not empty.
// The number of collateral inputs is below maximum allowed by protocol.
fn check_collaterals_number(
    collaterals: &[TransactionInput],
    prot_pps: &BabbageProtParams,
) -> ValidationResult { unreachable!() 







}

// Each collateral input refers to a verification-key address.
fn check_collaterals_address(collaterals: &[TransactionInput], utxos: &UTxOs) -> ValidationResult { unreachable!() 





















}

// The balance between collateral inputs and output contains only lovelace.
// The balance is not lower than the minimum allowed.
// The balance matches exactly the collateral annotated in the transaction body.
fn check_collaterals_assets(
    tx_body: &MintedTransactionBody,
    utxos: &UTxOs,
    prot_pps: &BabbageProtParams,
) -> ValidationResult { unreachable!() 








































}

fn val_from_multi_era_output(multi_era_output: &MultiEraOutput) -> Value { unreachable!() 










}

// The preservation of value property holds.
fn check_preservation_of_value(tx_body: &MintedTransactionBody, utxos: &UTxOs) -> ValidationResult { unreachable!() 














}

fn get_consumed(tx_body: &MintedTransactionBody, utxos: &UTxOs) -> Result<Value, ValidationError> { unreachable!() 









}

fn get_produced(tx_body: &MintedTransactionBody) -> Result<Value, ValidationError> { unreachable!() 












}

fn check_min_lovelace(
    tx_body: &MintedTransactionBody,
    prot_pps: &BabbageProtParams,
) -> ValidationResult { unreachable!() 










}

fn compute_min_lovelace(val: &Value, prot_pps: &BabbageProtParams) -> u64 { unreachable!() 

}

// The size of the value in each of the outputs should not be greater than the
// maximum allowed.
fn check_output_val_size(
    tx_body: &MintedTransactionBody,
    prot_pps: &BabbageProtParams,
) -> ValidationResult { unreachable!() 










}

fn check_network_id(tx_body: &MintedTransactionBody, network_id: &u8) -> ValidationResult { unreachable!() 


}

fn check_tx_outs_network_id(tx_body: &MintedTransactionBody, network_id: &u8) -> ValidationResult { unreachable!() 












}

// The network ID of the transaction body is either undefined or equal to the
// global network ID.
fn check_tx_network_id(tx_body: &MintedTransactionBody, network_id: &u8) -> ValidationResult { unreachable!() 






}

fn check_tx_size(size: &u32, prot_pps: &BabbageProtParams) -> ValidationResult { unreachable!() 




}

fn check_tx_ex_units(mtx: &MintedTx, prot_pps: &BabbageProtParams) -> ValidationResult { unreachable!() 


















}

// Each minted / burned asset is paired with an appropriate native script or
// Plutus script.
fn check_minting(tx_body: &MintedTransactionBody, mtx: &MintedTx) -> ValidationResult { unreachable!() 






































}

fn check_well_formedness(_tx_body: &MintedTransactionBody, _mtx: &MintedTx) -> ValidationResult { unreachable!() 

}

fn check_witness_set(mtx: &MintedTx, utxos: &UTxOs) -> ValidationResult { unreachable!() 
















































}

// Each minting policy or script hash in a script input address can be matched
// to a script in the transaction witness set, except when it can be found in a
// reference input
fn check_needed_scripts(
    tx_body: &MintedTransactionBody,
    utxos: &UTxOs,
    native_scripts: &[PolicyId],
    plutus_v1_scripts: &[PolicyId],
    plutus_v2_scripts: &[PolicyId],
    reference_scripts: &[PolicyId],
) -> ValidationResult { unreachable!() 


























































}

fn get_reference_script_hashes(tx_body: &MintedTransactionBody, utxos: &UTxOs) -> Vec<PolicyId> { unreachable!() 









}

fn check_input_scripts(
    tx_body: &MintedTransactionBody,
    native_scripts: &mut [(bool, PolicyId)],
    plutus_v1_scripts: &mut [(bool, PolicyId)],
    plutus_v2_scripts: &mut [(bool, PolicyId)],
    reference_scripts: &[PolicyId],
    utxos: &UTxOs,
) -> ValidationResult { unreachable!() 
































}

fn get_script_hashes_from_inputs(
    tx_body: &MintedTransactionBody,
    utxos: &UTxOs,
) -> Vec<(bool, ScriptHash)> { unreachable!() 







}

fn get_script_hash_from_input(input: &TransactionInput, utxos: &UTxOs) -> Option<ScriptHash> { unreachable!() 
















}

fn get_script_hash_from_reference_input(
    ref_input: &TransactionInput,
    utxos: &UTxOs,
) -> Option<PolicyId> { unreachable!() 



































}

fn check_minting_policies(
    tx_body: &MintedTransactionBody,
    native_scripts: &mut [(bool, PolicyId)],
    plutus_v1_scripts: &mut [(bool, PolicyId)],
    plutus_v2_scripts: &mut [(bool, PolicyId)],
    reference_scripts: &[PolicyId],
) -> ValidationResult { unreachable!() 






































}

// Each datum hash in a Plutus script input matches the hash of a datum in the
// transaction witness set
fn check_datums(
    tx_body: &MintedTransactionBody,
    utxos: &UTxOs,
    option_plutus_data: &Option<Vec<KeepRaw<PlutusData>>>,
) -> ValidationResult { unreachable!() 














}

// Each datum hash in a Plutus script input matches the hash of a datum in the
// transaction witness set.
fn check_input_datum_hash_in_witness_set(
    tx_body: &MintedTransactionBody,
    utxos: &UTxOs,
    plutus_data_hash: &mut [(bool, Hash<32>)],
) -> ValidationResult { unreachable!() 














}

// Extract datum hash if one is contained.
fn get_datum_hash(output: &MintedTransactionOutput) -> Option<Hash<32>> { unreachable!() 







}

fn find_plutus_datum_in_witness_set(
    hash: &Hash<32>,
    plutus_data_hash: &mut [(bool, Hash<32>)],
) -> ValidationResult { unreachable!() 







}

// Each datum in the transaction witness set can be related to the datum hash in
// a Plutus script input, or in a reference input, or in a regular output, or in
// the collateral return output
fn check_remaining_datums(
    plutus_data_hash: &[(bool, Hash<32>)],
    tx_body: &MintedTransactionBody,
    utxos: &UTxOs,
) -> ValidationResult { unreachable!() 






}

fn find_datum(hash: &Hash<32>, tx_body: &MintedTransactionBody, utxos: &UTxOs) -> ValidationResult { unreachable!() 





















































}

fn check_redeemers(
    plutus_v1_scripts: &[PolicyId],
    plutus_v2_scripts: &[PolicyId],
    reference_scripts: &[PolicyId],
    tx_body: &MintedTransactionBody,
    tx_wits: &MintedWitnessSet,
    utxos: &UTxOs,
) -> ValidationResult { unreachable!() 


















}

// Lexicographical sorting for inputs.
fn sort_inputs(unsorted_inputs: &[TransactionInput]) -> Vec<TransactionInput> { unreachable!() 



}

fn mk_plutus_script_redeemer_pointers(
    plutus_v1_scripts: &[PolicyId],
    plutus_v2_scripts: &[PolicyId],
    reference_scripts: &[PolicyId],
    tx_body: &MintedTransactionBody,
    utxos: &UTxOs,
) -> Vec<RedeemerPointer> { unreachable!() 


























}

// Lexicographical sorting for PolicyID's.
fn sort_policies(mint: &Mint) -> Vec<PolicyId> { unreachable!() 








}

fn is_phase_2_script(
    policy: &PolicyId,
    plutus_v1_scripts: &[PolicyId],
    plutus_v2_scripts: &[PolicyId],
    reference_scripts: &[PolicyId],
) -> bool { unreachable!() 









}

fn redeemer_pointers_coincide(
    redeemers: &[RedeemerPointer],
    plutus_scripts: &[RedeemerPointer],
) -> ValidationResult { unreachable!() 











}

// All required signers (needed by a Plutus script) have a corresponding match
// in the transaction witness set.
fn check_required_signers(
    required_signers: &Option<RequiredSigners>,
    vkey_wits: &Option<Vec<VKeyWitness>>,
    data_to_verify: &[u8],
) -> ValidationResult { unreachable!() 











}

// Try to find the verification key in the witnesses, and verify the signature.
fn find_and_check_req_signer(
    vkey_hash: &AddrKeyhash,
    vkey_wits: &[VKeyWitness],
    data_to_verify: &[u8],
) -> ValidationResult { unreachable!() 










}

fn check_vkey_input_wits(
    mtx: &MintedTx,
    vkey_wits: &Option<Vec<VKeyWitness>>,
    utxos: &UTxOs,
) -> ValidationResult { unreachable!() 





























}

fn check_vk_wit(
    payment_key_hash: &AddrKeyhash,
    wits: &mut [(bool, VKeyWitness)],
    data_to_verify: &[u8],
) -> ValidationResult { unreachable!() 











}

fn check_remaining_vk_wits(
    wits: &mut [(bool, VKeyWitness)],
    data_to_verify: &[u8],
) -> ValidationResult { unreachable!() 










}

fn check_languages(
    mtx: &MintedTx,
    utxos: &UTxOs,
    network_magic: &u32,
    network_id: &u8,
    block_slot: &u64,
) -> ValidationResult { unreachable!() 











}

fn available_langs(
    mtx: &MintedTx,
    utxos: &UTxOs,
    network_magic: &u32,
    network_id: &u8,
    block_slot: &u64,
) -> Vec<Language> { unreachable!() 







}

fn block_langs(network_magic: u32, network_id: u8, block_slot: u64) -> Vec<Language> { unreachable!() 






















}

fn allowed_langs(mtx: &MintedTx, utxos: &UTxOs) -> Vec<Language> { unreachable!() 










}

fn compute_all_outputs<'a>(
    mtx: &'a MintedTx,
    utxos: &'a UTxOs,
) -> Vec<&'a MintedTransactionOutput<'a>> { unreachable!() 























}

fn any_byron_addresses(all_outputs: &[&MintedTransactionOutput]) -> bool { unreachable!() 















}

fn any_datums_or_script_refs(all_outputs: &[&MintedTransactionOutput]) -> bool { unreachable!() 













}

fn any_reference_inputs(reference_inputs: &Option<Vec<TransactionInput>>) -> bool { unreachable!() 




}

fn tx_languages(mtx: &MintedTx, utxos: &UTxOs) -> Vec<Language> { unreachable!() 





































}

// The metadata of the transaction is valid.
fn check_auxiliary_data(tx_body: &MintedTransactionBody, mtx: &MintedTx) -> ValidationResult { unreachable!() 
















}

fn check_script_data_hash(
    tx_body: &MintedTransactionBody,
    mtx: &MintedTx,
    utxos: &UTxOs,
    network_magic: &u32,
    network_id: &u8,
    block_slot: &u64,
) -> ValidationResult { unreachable!() 







































}

// The Plutus data is encoded both as an indefinite-length and a definite-length
// array. Hence, two hashes are computed.
// TODO: compute only the necessary form, which requires knowing the original
// encoding in the MintedWitnessSet.
fn compute_script_integrity_hash(
    tx_languages: &[Language],
    plutus_data: &[PlutusData],
    redeemer: &[Redeemer],
    network_magic: &u32,
    network_id: &u8,
    block_slot: &u64,
) -> (Hash<32>, Hash<32>) { unreachable!() 






























}

// Precondition: !tx_languages.is_empty()
fn cost_model_cbor(
    tx_languages: &[Language],
    network_magic: u32,
    network_id: u8,
    block_slot: &u64,
) -> Vec<u8> { unreachable!() 































































































































































}

fn option_vec_is_empty<T>(option_vec: &Option<Vec<T>>) -> bool { unreachable!() 




}
