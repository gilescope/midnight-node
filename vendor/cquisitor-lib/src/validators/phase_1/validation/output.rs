use crate::validators::{
    input_contexts::ValidationInputContext,
    phase_1::errors::{Phase1Error, ValidationPhase1Error},
    validation_result::ValidationResult,
};
use cardano_serialization_lib::{self as csl, BigNum};

pub struct OutputValidator {
    pub oversized_outputs: Vec<(usize, u32)>, // (index, value_size)
    pub outputs_below_min_ada: Vec<(usize, i128, i128)>, // (index, actual_amount, min_amount)
    pub max_value_size: u32,
}

impl OutputValidator {
    pub fn new(
        tx_body: &csl::TransactionBody,
        validation_input_context: &ValidationInputContext,
    ) -> Self { unreachable!() 







































}

    pub fn validate(&self) -> ValidationResult { unreachable!() 



























}
}
