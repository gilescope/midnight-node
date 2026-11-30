use crate::{
    common::TxInput,
    js_error::JsError,
    validators::{
        helpers::normalize_script_ref,
        input_contexts::{UtxoInputContext, ValidationInputContext},
        phase_1::errors::{
            Phase1Error, Phase1Warning, ValidationPhase1Error, ValidationPhase1Warning,
        },
        validation_result::ValidationResult,
    },
};
use cardano_serialization_lib as csl;
use std::collections::HashSet;

const MAX_REFERENCE_SCRIPTS_SIZE: u64 = 200 * 1024;

pub struct TransactionLimitsValidator<'a> {
    pub actual_tx_size: u64,
    pub max_tx_size: u64,
    pub actual_execution_units: (u64, u64), // (memory, steps)
    pub max_execution_units: (u64, u64),
    pub actual_ref_scripts_size: u64,
    pub max_ref_scripts_size: u64,
    pub current_slot: u64,
    pub validity_interval: (Option<u64>, Option<u64>), // (start, end)
    pub inputs_sorted: bool,
    pub inputs_count: usize,
    pub ref_inputs: Vec<TxInput>,
    pub collateral_inputs: Vec<TxInput>,
    pub inputs: Vec<TxInput>,
    pub validation_input_context: &'a ValidationInputContext,
}

impl<'a> TransactionLimitsValidator<'a> {
    pub fn new(
        tx_size: usize,
        tx_body: &csl::TransactionBody,
        tx_witness_set: &csl::TransactionWitnessSet,
        validation_input_context: &'a ValidationInputContext,
    ) -> Result<Self, JsError> { unreachable!() 



























































































}

    pub fn validate(&self) -> ValidationResult { unreachable!() 



































































































































}
}

fn collect_utxos<'a>(
    tx_body: &csl::TransactionBody,
    validation_input_context: &'a ValidationInputContext,
) -> HashSet<&'a UtxoInputContext> { unreachable!() 

















}

fn calculate_total_reference_scripts_size(
    utxos: &HashSet<&UtxoInputContext>,
) -> Result<u64, String> { unreachable!() 











}

fn get_validity_interval(tx_body: &csl::TransactionBody) -> (Option<u64>, Option<u64>) { unreachable!() 








}

fn check_inputs_sorted(tx_body: &csl::TransactionBody) -> bool { unreachable!() 






















}
