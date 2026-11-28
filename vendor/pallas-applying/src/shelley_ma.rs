//! Utilities required for ShelleyMA-era transaction validation.

use crate::utils::{
    add_minted_value, add_values, aux_data_from_alonzo_minted_tx, empty_value,
    get_alonzo_comp_tx_size, get_lovelace_from_alonzo_val, get_payment_part, get_shelley_address,
    get_val_size_in_words, mk_alonzo_vk_wits_check_list, values_are_equal, verify_signature,
    AccountState, CertPointer, CertState, DState, PState, PoolParam,
    ShelleyMAError::*,
    ShelleyProtParams, UTxOs,
    ValidationError::{self, *},
    ValidationResult,
};
use pallas_addresses::{PaymentKeyHash, ScriptHash, ShelleyAddress, ShelleyPaymentPart};
use pallas_codec::minicbor::encode;
use pallas_crypto::hash::Hasher as PallasHasher;
use pallas_primitives::{
    alonzo::{
        Certificate::{self, *},
        Coin, Epoch, GenesisDelegateHash, Genesishash,
        InstantaneousRewardSource::*,
        InstantaneousRewardTarget::*,
        MintedTx, MintedWitnessSet, MoveInstantaneousReward, NativeScript, PolicyId, PoolKeyhash,
        StakeCredential::{self},
        TransactionBody, TransactionIndex, TransactionOutput, VKeyWitness, Value, VrfKeyhash,
    },
    byron::TxOut,
};
use pallas_traverse::{
    time::Slot, wellknown::GenesisValues, ComputeHash, Era, MultiEraInput, MultiEraOutput,
};

use std::{cmp::max, collections::HashMap, ops::Deref};
// TODO: remove when fixed missing args

#[allow(clippy::too_many_arguments)]
pub fn validate_shelley_ma_tx(
    mtx: &MintedTx,
    txix: TransactionIndex,
    utxos: &UTxOs,
    cert_state: &mut CertState,
    prot_pps: &ShelleyProtParams,
    acnt: &AccountState,
    block_slot: &u64,
    network_id: &u8,
    era: &Era,
) -> ValidationResult { unreachable!() 








































}

fn check_ins_not_empty(tx_body: &TransactionBody) -> ValidationResult { unreachable!() 




}

fn check_ins_in_utxos(tx_body: &TransactionBody, utxos: &UTxOs) -> ValidationResult { unreachable!() 






}

fn check_ttl(tx_body: &TransactionBody, block_slot: &u64) -> ValidationResult { unreachable!() 










}

fn check_tx_size(size: &u32, prot_pps: &ShelleyProtParams) -> ValidationResult { unreachable!() 




}

fn check_min_lovelace(
    tx_body: &TransactionBody,
    prot_pps: &ShelleyProtParams,
    era: &Era,
) -> ValidationResult { unreachable!() 













}

fn compute_min_lovelace(output: &TransactionOutput, prot_pps: &ShelleyProtParams) -> u64 { unreachable!() 








}

fn check_preservation_of_value(
    tx_body: &TransactionBody,
    utxos: &UTxOs,
    stk_dep_count: &u64,
    stk_refund_count: &u64,
    pool_count: &u64,
    era: &Era,
    prot_pps: &ShelleyProtParams,
) -> ValidationResult { unreachable!() 







}

fn get_consumed(
    tx_body: &TransactionBody,
    utxos: &UTxOs,
    stk_refund_count: &u64,
    era: &Era,
    prot_pps: &ShelleyProtParams,
) -> Result<Value, ValidationError> { unreachable!() 































}

fn get_produced(
    tx_body: &TransactionBody,
    stk_dep_count: &u64,
    pool_count: &u64,
    era: &Era,
    prot_pps: &ShelleyProtParams,
) -> Result<Value, ValidationError> { unreachable!() 

















}

fn check_fees(
    tx_body: &TransactionBody,
    size: &u32,
    prot_pps: &ShelleyProtParams,
) -> ValidationResult { unreachable!() 




}

fn check_network_id(tx_body: &TransactionBody, network_id: &u8) -> ValidationResult { unreachable!() 








}

fn check_metadata(tx_body: &TransactionBody, mtx: &MintedTx) -> ValidationResult { unreachable!() 
















}

fn check_witnesses(
    tx_body: &TransactionBody,
    tx_wits: &MintedWitnessSet,
    utxos: &UTxOs,
) -> ValidationResult { unreachable!() 






































}

fn check_vk_wit(
    payment_key_hash: &PaymentKeyHash,
    data_to_verify: &[u8],
    wits: &mut [(bool, VKeyWitness)],
) -> ValidationResult { unreachable!() 











}

fn check_native_script_witness(
    script_hash: &ScriptHash,
    wits: &Option<Vec<NativeScript>>,
) -> ValidationResult { unreachable!() 













}

fn check_remaining_vk_wits(
    wits: &mut Vec<(bool, VKeyWitness)>,
    data_to_verify: &[u8],
) -> ValidationResult { unreachable!() 










}

fn check_minting(tx_body: &TransactionBody, mtx: &MintedTx) -> ValidationResult { unreachable!() 






















}

fn compute_script_hash(script: &NativeScript) -> PolicyId { unreachable!() 




}

// Checks all certificates in order, and counts the relevant ones for computing
// deposits.
#[allow(clippy::too_many_arguments)]
fn check_certificates(
    cert_opt: &Option<Vec<Certificate>>,
    tx_ix: TransactionIndex,
    cert_state: &mut CertState,
    stk_dep_count: &mut u64,
    stk_refund_count: &mut u64,
    pool_count: &mut u64,
    acnt: &AccountState,
    slot: &Slot,
    stab_win: &Slot,
    prot_pps: &ShelleyProtParams,
) -> ValidationResult { unreachable!() 













































































}

fn check_stake_registration(
    stc: &StakeCredential,
    ptr: &CertPointer,
    ds: &mut DState,
) -> ValidationResult { unreachable!() 







}

fn check_stake_deregistration(stc: &StakeCredential, ds: &mut DState) -> ValidationResult { unreachable!() 










}

fn check_stake_delegation(
    stc: &StakeCredential,
    pk: &PoolKeyhash,
    ds: &mut DState,
    ps: &PState,
) -> ValidationResult { unreachable!() 








}

// Inserts a key-value pair if the key is not already in use, otherwise return
// the provided error.
fn insert_or_err<K, V, E>(map: &mut HashMap<K, V>, key: &K, value: &V, error: E) -> Result<(), E>
where
    K: Eq,
    K: std::hash::Hash,
    K: Clone,
    V: Clone,
{ unreachable!() 






}

fn check_pool_reg_or_update(
    pool_hash: &PoolKeyhash,
    pool_param: &PoolParam,
    min_pool_cost: &Coin,
    ps: &mut PState,
) -> ValidationResult { unreachable!() 












}

fn check_pool_retirement(
    pool_hash: &PoolKeyhash,
    repoch: &Epoch,
    cepoch: &Epoch,
    emax: &Epoch,
    ps: &mut PState,
) -> ValidationResult { unreachable!() 









}

fn check_genesis_key_delegation(
    gkh: &Genesishash,
    dkh: &GenesisDelegateHash, // called `vkh` in specs
    vrf: &VrfKeyhash,
    slot: &Slot,
    stab_win: &Slot,
    ds: &mut DState,
) -> ValidationResult { unreachable!() 






























}

fn check_mir(
    mir: &MoveInstantaneousReward,
    slot: &Slot,
    stab_win: &Slot,
    ds: &mut DState,
    acnt: &AccountState,
) -> ValidationResult { unreachable!() 




























}

#[inline]
// Called just `epoch` in specs
fn to_epoch(genesis: &GenesisValues, slot: &Slot) -> Epoch { unreachable!() 

}

#[inline]
// CamelCase in specs
fn first_slot(genesis: &GenesisValues, epoch: &Epoch) -> Slot { unreachable!() 

}

fn check_native_scripts(
    vkey_wits: &Vec<VKeyWitness>, // changed from alonzo
    native_scripts: &Vec<NativeScript>,
    low_bnd: &Option<u64>,
    upp_bnd: &Option<u64>,
) -> ValidationResult { unreachable!() 






}

fn eval_native_script(
    vkey_wits: &Vec<VKeyWitness>, // changed from alonzo
    native_script: &NativeScript,
    low_bnd: &Option<u64>,
    upp_bnd: &Option<u64>,
) -> bool { unreachable!() 






























}
