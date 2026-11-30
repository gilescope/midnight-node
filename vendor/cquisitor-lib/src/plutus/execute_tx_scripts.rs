use crate::bingen::wasm_bindgen;
use crate::js_error::JsError;
use crate::plutus::data_mapper::{to_pallas_cost_modesl, to_pallas_utxos};
use crate::common::{CostModels, UTxO};
use pallas_primitives::conway::{MintedTx, Redeemer, RedeemerTag};
use pallas_primitives::ExUnits;
use pallas_traverse::{Era, MultiEraTx};
use serde_json::{Map, Value};
use std::collections::HashSet;
use uplc::machine::cost_model::ExBudget;
use uplc::tx::error::Error;
use uplc::tx::{eval, eval_phase_one, ResolvedInput, SlotConfig};
use uplc::tx::{iter_redeemers, DataLookupTable};
use crate::js_value::{from_js_value, from_serde_json_value, JsValue};

#[wasm_bindgen]
pub fn get_utxo_list_from_tx(tx_hex: &str) -> Result<Vec<String>, JsError> {
    let tx_bytes = hex::decode(tx_hex).map_err(|e| JsError::new(&e.to_string()))?;
    let mtx = MultiEraTx::decode_for_era(Era::Conway, &tx_bytes)
        .map_err(|e| JsError::new(&e.to_string()))?;
    let tx = match mtx {
        MultiEraTx::Conway(tx) => tx.into_owned(),
        _ => return Err(JsError::new("Invalid transaction type")),
    };

    Ok(collect_inputs(&tx))
}

#[wasm_bindgen]
pub fn execute_tx_scripts(
    tx_hex: &str,
    utxo_json: JsValue,
    cost_models_json: JsValue,
) -> Result<JsValue, JsError> {
    let tx_bytes = hex::decode(tx_hex).map_err(|e| JsError::new(&e.to_string()))?;
    let mtx = MultiEraTx::decode_for_era(Era::Conway, &tx_bytes)
        .map_err(|e| JsError::new(&e.to_string()))?;
    let tx = match mtx {
        MultiEraTx::Conway(tx) => tx.into_owned(),
        _ => return Err(JsError::new("Invalid transaction type")),
    };

    // Gather all input identifiers from the transaction.
    let request_utxos = collect_inputs(&tx);

    // Deserialize UTxO data and convert to the internal representation.
    let decoded_utxos: Vec<UTxO> = from_js_value(&utxo_json).map_err(|e| JsError::new(&e.to_string()))?;
    let utxos = to_pallas_utxos(&decoded_utxos)?;

    check_missed_utxos(&request_utxos, &decoded_utxos)?;

    let slot_config = SlotConfig::default();

    let cost_models: CostModels =
        from_js_value(&cost_models_json).map_err(|e| JsError::new(&e.to_string()))?;
    let cost_models = to_pallas_cost_modesl(&cost_models);
    let exec_result = eval_all_redeemers(&tx, &utxos, Some(&cost_models), &slot_config, false)?;

    from_serde_json_value(&build_response_object(exec_result)).map_err(|e| JsError::new(&e.to_string()))
}

/// Collects all input identifiers (including reference inputs and collateral)
/// from the given transaction.
fn collect_inputs(tx: &MintedTx) -> Vec<String> { unreachable!() 














}

/// Checks whether the UTXOs requested in the transaction are present in the API response.
fn check_missed_utxos(request_utxos: &[String], utxos: &[UTxO]) -> Result<(), JsError> { unreachable!() 

















}

/// Builds a JSON response object from the evaluation results.
fn build_response_object(
    exec_result: Vec<Result<(Redeemer, Redeemer), (Redeemer, Error)>>,
) -> Value { unreachable!() 





























}

/// Converts execution units to a JSON value.
fn exec_units_to_json(exec_unit: ExUnits) -> Value { unreachable!() 




}

/// Converts a redeemer tag to its string representation.
fn redeemer_tag_to_string(tag: &RedeemerTag) -> String { unreachable!() 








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
    run_phase_one: bool,
) -> Result<Vec<Result<(Redeemer, Redeemer), (Redeemer, Error)>>, JsError> { unreachable!() 



































}
