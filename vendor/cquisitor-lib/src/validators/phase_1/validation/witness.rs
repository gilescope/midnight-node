use crate::{
    js_error::JsError,
    validators::{
        helpers::{normalize_script_ref, string_to_csl_address},
        input_contexts::ValidationInputContext,
        phase_1::{
            converter::pp_cost_model_to_csl,
            errors::{Phase1Error, ValidationPhase1Error},
            validation::NativeScriptExecutor,
        },
        validation_result::ValidationResult,
    },
};
use cardano_serialization_lib::{self as csl, Redeemers};
use std::collections::{HashMap, HashSet};

pub enum ScriptType {
    NativeScript,
    PlutusScript,
    UnknownScript,
}

#[derive(Debug, Clone)]
pub enum WitnessSource {
    /// Witness provided in witness set
    WitnessSet(u32),
    /// Script available through reference input
    ReferenceInput(csl::TransactionInput, u32),
    Input(csl::TransactionInput, u32),
}

impl WitnessSource {
    pub fn get_location(&self, entity_name: &str) -> String { unreachable!() 







}
}

#[derive(Debug, Clone)]
pub struct RequiredVKeyWitness {
    pub key_hash: csl::Ed25519KeyHash,
    pub location: String,
    pub entity_index: u32,
}

#[derive(Debug, Clone)]
pub struct RequiredScriptWitness {
    pub script_hash: csl::ScriptHash,
    pub location: String,
    pub entity_index: u32,
}

#[derive(Debug, Clone)]
pub struct RequiredRedeemerWitness {
    pub tag: csl::RedeemerTag,
    pub index: u32,
    pub location: String,
    pub entity_index: u32,
}

#[derive(Debug, Clone)]
pub struct RequiredDatumWitness {
    pub datum_hash: csl::DataHash,
    pub location: String,
    pub entity_index: u32,
}

pub struct WitnessValidator<'a> {
    /// Required VKey witnesses
    pub required_vkey_witnesses: Vec<RequiredVKeyWitness>,
    /// Required native script witnesses
    pub required_native_script_witnesses: Vec<RequiredScriptWitness>,
    /// Required plutus script witnesses
    pub required_plutus_script_witnesses: Vec<RequiredScriptWitness>,
    /// Required redeemer witnesses
    pub required_redeemer_witnesses: Vec<RequiredRedeemerWitness>,
    /// Required datum witnesses
    pub required_datum_witnesses: Vec<RequiredDatumWitness>,
    /// Required unknown script witnesses
    pub required_unknown_script_witnesses: Vec<RequiredScriptWitness>,
    /// Set of provided VKey witnesses
    pub provided_vkey_witnesses: HashMap<csl::Ed25519KeyHash, u32>,
    /// Map of native script hashes to their sources
    pub native_script_sources: HashMap<csl::ScriptHash, WitnessSource>,
    pub provided_native_scripts: HashMap<csl::ScriptHash, csl::NativeScript>,
    pub native_scripts_signature_candidates: HashSet<csl::Ed25519KeyHash>,
    /// Map of plutus script hashes to their sources
    pub plutus_script_sources: HashMap<csl::ScriptHash, WitnessSource>,
    pub plutus_script_versions: HashMap<csl::ScriptHash, csl::Language>,
    /// Map of datum hashes to their sources
    pub datum_sources: HashMap<csl::DataHash, WitnessSource>,
    pub output_datums_hashes: HashSet<csl::DataHash>,
    /// Set of provided redeemers by (tag, index)
    pub provided_redeemers: HashSet<(csl::RedeemerTag, u32)>,
    /// Validation context
    pub validation_input_context: &'a ValidationInputContext,

    pub invalid_signatures: HashMap<csl::Ed25519KeyHash, u32>,
    pub valid_signatures: HashMap<csl::Ed25519KeyHash, u32>,
    pub invalid_native_scripts: HashMap<csl::ScriptHash, WitnessSource>,
    pub used_plutus_versions: HashSet<csl::LanguageKind>,
    pub expected_script_data_hash: Option<String>,
    pub provided_script_data_hash: Option<String>,
}

impl<'a> WitnessValidator<'a> {
    pub fn new(
        tx_body: &csl::TransactionBody,
        tx_witness_set: &csl::TransactionWitnessSet,
        tx_hash: &csl::TransactionHash,
        validation_input_context: &'a ValidationInputContext,
    ) -> Result<Self, JsError> { unreachable!() 

















































}

    fn collect_script_data_hash(
        &mut self,
        tx_body: &csl::TransactionBody,
        tx_witness_set: &csl::TransactionWitnessSet,
    ) -> Result<(), String> { unreachable!() 







}

    fn collect_used_plutus_versions(&mut self) { unreachable!() 








}

    fn collect_invalid_native_scripts(&mut self) -> Result<(), String> { unreachable!() 























}

    fn collect_output_datums_hashes(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 







}

    fn collect_provided_witnesses(
        &mut self,
        tx_body: &csl::TransactionBody,
        tx_witness_set: &csl::TransactionWitnessSet,
        tx_hash: &csl::TransactionHash,
    ) -> Result<(), String> { unreachable!() 











































































}

    fn collect_scripts_and_datums_from_any_inputs(
        &mut self,
        inputs: &csl::TransactionInputs,
        is_reference_inputs: bool,
    ) -> Result<(), String> { unreachable!() 














































}

    /// Determines script type by its hash
    fn determine_script_type(&self, script_hash: &csl::ScriptHash) -> ScriptType { unreachable!() 







}

    /// Adds required witnesses for script based on its type
    /// If script is unknown, adds UnknownScript requirement
    fn add_script_witness_requirement(
        &mut self,
        script_hash: csl::ScriptHash,
        location: String,
        entity_index: u32,
        redeemer_tag: Option<csl::RedeemerTag>,
        datum_hash: Option<csl::DataHash>,
    ) { unreachable!() 

















































}

    fn collect_required_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 























}

    fn collect_native_scripts_signature_candidates(&mut self) { unreachable!() 









}

    fn collect_input_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 
















































}

    fn collect_collateral_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 























}

    fn collect_withdrawal_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 































}

    fn collect_certificate_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 






}

    fn collect_certificate_witness(&mut self, cert: &csl::Certificate, index: u32) { unreachable!() 



































































































































































}

    fn add_certificate_credential_witness(
        &mut self,
        credential: csl::Credential,
        location: String,
        index: u32,
    ) { unreachable!() 






















}

    fn collect_voting_proposal_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 



















}

    fn collect_vote_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 








































































}

    fn collect_mint_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 















}

    fn collect_required_signer_witnesses(&mut self, tx_body: &csl::TransactionBody) { unreachable!() 










}

    pub fn calulucate_actual_script_data_hash(
        &self,
        tx_witness_set: &csl::TransactionWitnessSet,
    ) -> Result<Option<String>, String> { unreachable!() 












































}

    pub fn validate(&self) -> ValidationResult { unreachable!() 















































































































































































































}
}

fn get_native_script_key_hashes(native_script: &csl::NativeScript) -> HashSet<csl::Ed25519KeyHash> { unreachable!() 



}

fn get_native_script_key_hashes_internal(
    native_script: &csl::NativeScript,
    key_hashes: &mut HashSet<csl::Ed25519KeyHash>,
) { unreachable!() 































}
