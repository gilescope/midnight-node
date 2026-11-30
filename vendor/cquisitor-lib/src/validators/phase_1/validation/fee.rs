use crate::{
    js_error::JsError,
    validators::{
        common::FeeDecomposition,
        input_contexts::{UtxoInputContext, ValidationInputContext},
        phase_1::errors::{
            Phase1Error, Phase1Warning, ValidationPhase1Error, ValidationPhase1Warning,
        },
        validation_result::ValidationResult,
    },
};
use cardano_serialization_lib as csl;

pub struct FeeValidator {
    pub fee_decomposition: FeeDecomposition,
    pub actual_fee: u64,
    pub expected_fee: u64,
}

impl FeeValidator {
    pub fn new<'a>(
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
) -> Vec<&'a UtxoInputContext> { unreachable!() 
















}
