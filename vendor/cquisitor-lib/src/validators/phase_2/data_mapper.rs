use std::collections::HashMap;
use std::convert::{TryFrom, TryInto};
use cardano_serialization_lib::Address;
use pallas_codec::utils::{Bytes, CborWrap, NonEmptyKeyValuePairs, PositiveCoin};
use uplc::{tx::ResolvedInput, TransactionInput, Hash};
use pallas_primitives::{conway::{
    AssetName, Coin, DatumOption, PlutusData, PolicyId,
    PostAlonzoTransactionOutput, ScriptRef, TransactionOutput, Value,
}, DatumHash, Fragment};
use crate::js_error::JsError;
use crate::common::{Asset, CostModels, TxOutput};
use crate::validators::helpers::normalize_script_ref_raw;
use crate::validators::input_contexts::UtxoInputContext;
use cardano_serialization_lib as csl;

pub fn to_pallas_cost_modesl(cost_models: &CostModels) -> pallas_primitives::conway::CostModels { unreachable!() 





}

pub fn to_pallas_utxos(utxos: &Vec<UtxoInputContext>) -> Result<Vec<ResolvedInput>, JsError> { unreachable!() 

























}

pub fn to_pallas_script_ref(
    script_ref: &Option<String>,
) -> Result<Option<CborWrap<ScriptRef>>, JsError> { unreachable!() 









}

pub fn to_pallas_datum(utxo_output: &TxOutput) -> Result<Option<DatumOption>, JsError> { unreachable!() 




















}

pub fn try_decode_from_json(json: &str) -> Option<PlutusData> { unreachable!() 







}

pub fn to_pallas_value(assets: &Vec<Asset>) -> Result<Value, JsError> { unreachable!() 








}

pub fn to_pallas_multi_asset_value(assets: &Vec<Asset>) -> Result<Value, JsError> { unreachable!() 







































}