use crate::validators::{
    phase_1::errors::{Phase1Error, ValidationPhase1Error},
    validation_result::ValidationResult,
};
use cardano_serialization_lib as csl;

pub struct AuxiliaryDataValidator {
    pub auxiliary_data: Option<csl::AuxiliaryData>,
    pub expected_auxiliary_data_hash: Option<csl::AuxiliaryDataHash>,
    pub actual_auxiliary_data_hash: Option<csl::AuxiliaryDataHash>,
}

impl AuxiliaryDataValidator {
    pub fn new(tx_body: &csl::TransactionBody, auxiliary_data: Option<csl::AuxiliaryData>) -> Self { unreachable!() 












}

    pub fn validate(&self) -> ValidationResult { unreachable!() 




































}
}
