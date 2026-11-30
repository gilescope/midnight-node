use pallas_codec::utils::Bytes;
use pallas_primitives::conway::{CostModel, CostModels, Language, MintedTx, Redeemer, RedeemerTag};
use uplc::{
    ast::{FakeNamedDeBruijn, NamedDeBruijn, Program},
    machine::cost_model::ExBudget,
    tx::{
        script_context::{
            find_script, DataLookupTable, PlutusScript, ScriptContext, TxInfo, TxInfoV1, TxInfoV2,
            TxInfoV3,
        },
        to_plutus_data::ToPlutusData,
        ResolvedInput, SlotConfig,
    },
    PlutusData,
};

use crate::{
    common::ExUnits,
    validators::{
        common::NetworkType, phase_2::errors::Phase2Error, validation_result::EvalRedeemerResult,
    },
};

use crate::validators::validation_result::RedeemerTag as ValidatorRedeemerTag;

pub fn slot_config_network(network: &NetworkType) -> SlotConfig { unreachable!() 

















}

pub fn eval_redeemer(
    tx: &MintedTx,
    utxos: &[ResolvedInput],
    slot_config: &SlotConfig,
    redeemer: &Redeemer,
    lookup_table: &DataLookupTable,
    cost_mdls_opt: Option<&CostModels>,
    initial_budget: &ExBudget,
) -> (EvalRedeemerResult, Option<Phase2Error>) { unreachable!() 
























































































































































}

fn eval_redeemer_result(
    redeemer: &Redeemer,
    error: Phase2Error,
) -> (EvalRedeemerResult, Option<Phase2Error>) { unreachable!() 













}

fn language_to_string(language: &Language) -> String { unreachable!() 





}

fn map_tag_to_redeemer_tag(tag: &RedeemerTag) -> ValidatorRedeemerTag { unreachable!() 








}
