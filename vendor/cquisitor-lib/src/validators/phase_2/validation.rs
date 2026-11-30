use crate::js_error::JsError;
use crate::validators::input_contexts::ValidationInputContext;
use crate::validators::phase_2::data_mapper::{to_pallas_cost_modesl, to_pallas_utxos};
use crate::validators::phase_2::errors::{Phase2Error, Phase2Warning, ValidationPhase2Error, ValidationPhase2Warning};
use crate::validators::phase_2::eval_redeemer::{eval_redeemer, slot_config_network};
use crate::validators::validation_result::{EvalRedeemerResult, ValidationResult};
use pallas_primitives::conway::{MintedTx, Redeemer};
use pallas_traverse::{Era, MultiEraTx};
use std::collections::HashSet;
use uplc::machine::cost_model::ExBudget;
use uplc::tx::{ResolvedInput, SlotConfig};
use uplc::tx::{iter_redeemers, DataLookupTable};
use crate::validators::validation_result::RedeemerTag as ValidatorRedeemerTag;

pub fn phase_2_validation(
    tx_hex: &str,
    validation_input_context: &ValidationInputContext,
) -> Result<ValidationResult, JsError> { unreachable!() 






















}

/// Collects all input identifiers (including reference inputs and collateral)
/// from the given transaction.
fn collect_inputs(tx: &MintedTx) -> Vec<String> { unreachable!() 














}

/// Checks whether the UTXOs requested in the transaction are present in the API response.
fn check_missed_utxos(request_utxos: &[String], utxos: &[ResolvedInput]) -> Result<(), JsError> { unreachable!() 

















}

/// Formats a transaction input into the expected "txhash#index" string format.
fn input_to_request_format(input: &pallas_primitives::TransactionInput) -> String { unreachable!() 

}

/// Evaluates all redeemers in the transaction.
fn eval_all_redeemers(
    tx: &MintedTx,
    utxos: &[ResolvedInput],
    cost_mdls: Option<&pallas_primitives::conway::CostModels>,
    slot_config: &SlotConfig,
) -> ValidationResult { unreachable!() 



















































}

fn redeemer_to_tx_locations(redeemer: &EvalRedeemerResult, redeemer_index: usize) -> Vec<String> { unreachable!() 






}

fn redeemer_tag_to_tx_location(redeemer_tag: &ValidatorRedeemerTag, redeemer_index: u64) -> String { unreachable!() 








}