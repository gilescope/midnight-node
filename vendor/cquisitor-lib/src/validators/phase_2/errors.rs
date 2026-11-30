use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;

use crate::{common::ExUnits, validators::phase_2::hints::{get_error_hint, get_warning_hint}};

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone)]
pub struct ValidationPhase2Error {
    pub error: Phase2Error,
    pub error_message: String,
    pub locations: Vec<String>,
    pub hint: Option<String>,
}

impl ValidationPhase2Error {
    pub fn new(error: Phase2Error, location: String) -> Self { unreachable!() 








}

    pub fn new_with_locations(error: Phase2Error, locations: &[String]) -> Self { unreachable!() 








}
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
pub struct ValidationPhase2Warning {
    pub warning: Phase2Warning,
    pub locations: Vec<String>,
    pub hint: Option<String>,
}

impl ValidationPhase2Warning {
    pub fn new(warning: Phase2Warning, location: String) -> Self { unreachable!() 






}

    pub fn new_with_locations(warning: Phase2Warning, locations: &[String]) -> Self { unreachable!() 






}
}

/// Phase 1 validation errors
#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone)]
pub enum Phase2Error {
    NoEnoughBudget {
        expected_budget: ExUnits,
        actual_budget: ExUnits,
    },
    InvalidRedeemerIndex {
        tag: String,
        index: u64,
    },
    MachineError { error: String },
    NativeScriptIsReferencedByRedeemer,
    CostModelNotFound { language: String },
    ScriptDecodeError { error: String },
    BuildTxContextError { error: String },
    MissingScriptForRedeemer { error: String },
}

impl Phase2Error {
    pub fn to_string(&self) -> String { unreachable!() 





























}
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
pub enum Phase2Warning {
    BudgetIsBiggerThanExpected {
        expected_budget: ExUnits,
        actual_budget: ExUnits,
    },
}

impl Phase2Warning {
    pub fn to_string(&self) -> String { unreachable!() 








}
}