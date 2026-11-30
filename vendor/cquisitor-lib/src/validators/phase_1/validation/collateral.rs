use crate::validators::{
    helpers::{csl_tx_input_to_string, string_to_csl_address},
    input_contexts::ValidationInputContext,
    phase_1::errors::{Phase1Error, Phase1Warning, ValidationPhase1Error, ValidationPhase1Warning},
    validation_result::ValidationResult,
    value::Value,
};
use cardano_serialization_lib::{self as csl, BigNum};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidInputType {
    PaymentCredentialIsScript,
    AddressIsReward,
    HasNonAdaAssets,
}

pub struct CollateralValidator {
    pub invalid_inputs: Vec<(csl::TransactionInput, u32, InvalidInputType)>,
    pub total_input: Option<Value>,
    pub collateral_return: Option<Value>,
    pub total_collateral: Option<i128>,
    pub actual_collateral: Option<Value>,
    pub estimated_minimal_collateral: i128,
    pub actual_number_of_inputs: u32,
    pub max_number_of_inputs: u32,
    pub need_collateral: bool,
    pub min_ada_for_collateral_return: Option<i128>,
}

impl CollateralValidator {
    pub fn new(
        tx_body: &csl::TransactionBody,
        tx_witness_set: &csl::TransactionWitnessSet,
        validation_input_context: &ValidationInputContext,
    ) -> Self { unreachable!() 











































}

    pub fn validate(&self) -> ValidationResult { unreachable!() 

































































































































}
}

fn calculate_total_input(
    tx_body: &csl::TransactionBody,
    validation_input_context: &ValidationInputContext,
) -> Option<Value> { unreachable!() 


















}

fn calculate_total_output(tx_body: &csl::TransactionBody) -> Option<Value> { unreachable!() 





}

fn get_total_collateral(tx_body: &csl::TransactionBody) -> Option<i128> { unreachable!() 





}

fn calculate_estimated_minimal_collateral(
    tx_body: &csl::TransactionBody,
    validation_input_context: &ValidationInputContext,
    need_collateral: bool,
) -> i128 { unreachable!() 










}

fn is_need_collateral(tx_witness_set: &csl::TransactionWitnessSet) -> bool { unreachable!() 




}

fn find_script_payment_inputs(
    tx_body: &csl::TransactionBody,
    validation_input_context: &ValidationInputContext,
) -> Vec<(csl::TransactionInput, u32, InvalidInputType)> { unreachable!() 




























}

fn find_reward_address_inputs(
    tx_body: &csl::TransactionBody,
    validation_input_context: &ValidationInputContext,
) -> Vec<(csl::TransactionInput, u32, InvalidInputType)> { unreachable!() 
























}

fn find_non_ada_inputs(
    tx_body: &csl::TransactionBody,
    validation_input_context: &ValidationInputContext,
) -> Vec<(csl::TransactionInput, u32, InvalidInputType)> { unreachable!() 






















}

fn calculate_min_ada_for_collateral_return(
    tx_body: &csl::TransactionBody,
    validation_input_context: &ValidationInputContext,
) -> Option<i128> { unreachable!() 













}
