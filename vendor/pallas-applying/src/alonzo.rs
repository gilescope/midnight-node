//! Utilities required for Alonzo-era transaction validation.

use crate::utils::{
    add_minted_value, add_values, aux_data_from_alonzo_minted_tx, compute_native_script_hash,
    compute_plutus_v1_script_hash, empty_value, get_alonzo_comp_tx_size,
    get_lovelace_from_alonzo_val, get_payment_part, get_shelley_address, get_val_size_in_words,
    mk_alonzo_vk_wits_check_list, values_are_equal, verify_signature,
    AlonzoError::*,
    AlonzoProtParams, UTxOs,
    ValidationError::{self, *},
    ValidationResult,
};
use hex;
use pallas_addresses::{ScriptHash, ShelleyAddress, ShelleyPaymentPart};
use pallas_codec::{
    minicbor::{encode, Encoder},
    utils::{Bytes, KeepRaw},
};
use pallas_crypto::hash::Hash;
use pallas_primitives::{
    alonzo::{
        AddrKeyhash, Mint, MintedTx, MintedWitnessSet, Multiasset, NativeScript, PlutusData,
        PlutusScript, PolicyId, Redeemer, RedeemerPointer, RedeemerTag, RequiredSigners,
        TransactionBody, TransactionInput, TransactionOutput, VKeyWitness, Value,
    },
    byron::TxOut,
};
use pallas_traverse::{MultiEraInput, MultiEraOutput, OriginalHash};
use std::ops::Deref;

pub fn validate_alonzo_tx(
    mtx: &MintedTx,
    utxos: &UTxOs,
    prot_pps: &AlonzoProtParams,
    block_slot: &u64,
    network_id: &u8,
) -> ValidationResult { unreachable!() 

















}

// The set of transaction inputs is not empty.
fn check_ins_not_empty(tx_body: &TransactionBody) -> ValidationResult { unreachable!() 




}

// All transaction inputs and collateral inputs are in the set of (yet) unspent
// transaction outputs.
fn check_ins_and_collateral_in_utxos(tx_body: &TransactionBody, utxos: &UTxOs) -> ValidationResult { unreachable!() 
















}

// The block slot is contained in the transaction validity interval, and the
// upper bound is translatable to UTC time.
fn check_tx_validity_interval(
    tx_body: &TransactionBody,
    mtx: &MintedTx,
    block_slot: &u64,
) -> ValidationResult { unreachable!() 


}

// If defined, the lower bound of the validity time interval does not exceed the
// block slot.
fn check_lower_bound(tx_body: &TransactionBody, block_slot: &u64) -> ValidationResult { unreachable!() 










}

// If defined, the upper bound of the validity time interval is not exceeded by
// the block slot, and it is translatable to UTC time.
fn check_upper_bound(
    tx_body: &TransactionBody,
    _mtx: &MintedTx,
    block_slot: &u64,
) -> ValidationResult { unreachable!() 











}

fn check_fee(
    tx_body: &TransactionBody,
    size: &u32,
    mtx: &MintedTx,
    utxos: &UTxOs,
    prot_pps: &AlonzoProtParams,
) -> ValidationResult { unreachable!() 





}

// The fee paid by the transaction should be greater than or equal to the
// minimum fee.
fn check_min_fee(
    tx_body: &TransactionBody,
    size: &u32,
    prot_pps: &AlonzoProtParams,
) -> ValidationResult { unreachable!() 




}

fn presence_of_plutus_scripts(mtx: &MintedTx) -> bool { unreachable!() 





}

fn check_collaterals(
    tx_body: &TransactionBody,
    utxos: &UTxOs,
    prot_pps: &AlonzoProtParams,
) -> ValidationResult { unreachable!() 







}

// The set of collateral inputs is not empty.
// The number of collateral inputs is below maximum allowed by protocol.
fn check_collaterals_number(
    collaterals: &[TransactionInput],
    prot_pps: &AlonzoProtParams,
) -> ValidationResult { unreachable!() 








}

// Each collateral input refers to a verification-key address.
fn check_collaterals_address(collaterals: &[TransactionInput], utxos: &UTxOs) -> ValidationResult { unreachable!() 
















}

// Collateral inputs contain only lovelace, and in a number not lower than the
// minimum allowed.
fn check_collaterals_assets(
    tx_body: &TransactionBody,
    utxos: &UTxOs,
    prot_pps: &AlonzoProtParams,
) -> ValidationResult { unreachable!() 


































}

// The preservation of value property holds.
fn check_preservation_of_value(tx_body: &TransactionBody, utxos: &UTxOs) -> ValidationResult { unreachable!() 










}

fn get_consumed(tx_body: &TransactionBody, utxos: &UTxOs) -> Result<Value, ValidationError> { unreachable!() 


















}

fn get_produced(tx_body: &TransactionBody) -> Result<Value, ValidationError> { unreachable!() 





}

// All transaction outputs should contain at least the minimum lovelace.
fn check_min_lovelace(tx_body: &TransactionBody, prot_pps: &AlonzoProtParams) -> ValidationResult { unreachable!() 






}

fn compute_min_lovelace(output: &TransactionOutput, prot_pps: &AlonzoProtParams) -> u64 { unreachable!() 






}

// The size of the value in each of the outputs should not be greater than the
// maximum allowed.
fn check_output_val_size(
    tx_body: &TransactionBody,
    prot_pps: &AlonzoProtParams,
) -> ValidationResult { unreachable!() 






}

// The network ID of the transaction and its output addresses is correct.
fn check_network_id(tx_body: &TransactionBody, network_id: &u8) -> ValidationResult { unreachable!() 


}

// The network ID of each output matches the global network ID.
fn check_tx_outs_network_id(tx_body: &TransactionBody, network_id: &u8) -> ValidationResult { unreachable!() 








}

// The network ID of the transaction body is either undefined or equal to the
// global network ID.
fn check_tx_network_id(tx_body: &TransactionBody, network_id: &u8) -> ValidationResult { unreachable!() 






}

// The transaction size does not exceed the protocol limit.
fn check_tx_size(size: &u32, prot_pps: &AlonzoProtParams) -> ValidationResult { unreachable!() 




}

// The number of execution units of the transaction should not exceed the
// maximum allowed.
fn check_tx_ex_units(mtx: &MintedTx, prot_pps: &AlonzoProtParams) -> ValidationResult { unreachable!() 


















}

fn check_witness_set(mtx: &MintedTx, utxos: &UTxOs) -> ValidationResult { unreachable!() 

















}

// The set of needed scripts (minting policies, native scripts and Plutus
// scripts needed to validate the transaction) equals the set of scripts
// contained in the transaction witnesses set.
fn check_needed_scripts_are_included(
    tx_body: &TransactionBody,
    utxos: &UTxOs,
    native_scripts: &[NativeScript],
    plutus_v1_scripts: &[PlutusScript<1>],
) -> ValidationResult { unreachable!() 



















}

fn check_datums(
    tx_body: &TransactionBody,
    utxos: &UTxOs,
    option_plutus_data: &Option<Vec<KeepRaw<PlutusData>>>,
) -> ValidationResult { unreachable!() 






}

// Each datum hash in a Plutus script input matches the hash of a datum in the
// transaction witness set.
fn check_input_datum_hash_in_witness_set(
    tx_body: &TransactionBody,
    utxos: &UTxOs,
    plutus_data: &mut [(bool, &KeepRaw<PlutusData>)],
) -> ValidationResult { unreachable!() 














}

fn find_datum_hash(
    datum_hash: Hash<32>,
    plutus_data: &mut [(bool, &KeepRaw<PlutusData>)],
) -> ValidationResult { unreachable!() 








}

// Each datum object in the transaction witness set corresponds either to an
// output datum hash or to the datum hash of a Plutus script input.
fn check_datums_from_witness_set_in_inputs_or_outputs(
    tx_body: &TransactionBody,
    plutus_data: &[(bool, &KeepRaw<PlutusData>)],
) -> ValidationResult { unreachable!() 






}

fn find_datum(datum: &KeepRaw<PlutusData>, outputs: &[TransactionOutput]) -> ValidationResult { unreachable!() 








}

// The set of redeemers in the transaction witness set should match the set of
// Plutus scripts needed to validate the transaction.
fn check_redeemers(
    tx_body: &TransactionBody,
    tx_wits: &MintedWitnessSet,
    utxos: &UTxOs,
) -> ValidationResult { unreachable!() 

















}

fn mk_plutus_script_redeemer_pointers(
    sorted_inputs: &[TransactionInput],
    mint: &Option<Multiasset<i64>>,
    tx_wits: &MintedWitnessSet,
    utxos: &UTxOs,
) -> Vec<RedeemerPointer> { unreachable!() 




































}

// Lexicographical sorting for inputs.
fn sort_inputs(unsorted_inputs: &[TransactionInput]) -> Vec<TransactionInput> { unreachable!() 



}

// Lexicographical sorting for PolicyID's.
fn sort_policies(mint: &Mint) -> Vec<PolicyId> { unreachable!() 








}

fn redeemer_pointers_coincide(
    redeemers: &[RedeemerPointer],
    plutus_scripts: &[RedeemerPointer],
) -> ValidationResult { unreachable!() 











}

fn check_script_inputs(
    tx_body: &TransactionBody,
    native_scripts: &mut [(bool, NativeScript)],
    plutus_v1_scripts: &mut [(bool, PlutusScript<1>)],
    utxos: &UTxOs,
) -> ValidationResult { unreachable!() 























}

fn get_script_hashes(tx_body: &TransactionBody, utxos: &UTxOs) -> Vec<(bool, ScriptHash)> { unreachable!() 







}

fn get_script_hash_from_input(input: &TransactionInput, utxos: &UTxOs) -> Option<ScriptHash> { unreachable!() 








}

fn check_minting_policies(
    tx_body: &TransactionBody,
    native_scripts: &mut [(bool, NativeScript)],
    plutus_v1_scripts: &mut [(bool, PlutusScript<1>)],
) -> ValidationResult { unreachable!() 





























}

// The owner of each transaction input and each collateral input should have
// signed the transaction.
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

// The required script languages are included in the protocol parameters.
fn check_languages(_mtx: &MintedTx, _prot_pps: &AlonzoProtParams) -> ValidationResult { unreachable!() 

}

// The metadata of the transaction is valid.
fn check_auxiliary_data(tx_body: &TransactionBody, mtx: &MintedTx) -> ValidationResult { unreachable!() 
















}

// The script data integrity hash matches the hash of the redeemers, languages
// and datums of the transaction witness set.
fn check_script_data_hash(tx_body: &TransactionBody, mtx: &MintedTx) -> ValidationResult { unreachable!() 




























}

fn compute_script_integrity_hash(plutus_data: &[PlutusData], redeemer: &[Redeemer]) -> Hash<32> { unreachable!() 














}

fn cost_model_cbor() -> Vec<u8> { unreachable!() 





}

fn option_vec_is_empty<T>(option_vec: &Option<Vec<T>>) -> bool { unreachable!() 




}

// Each minted / burned asset is paired with an appropriate native script or
// Plutus script.
fn check_minting(tx_body: &TransactionBody, mtx: &MintedTx) -> ValidationResult { unreachable!() 






























}
