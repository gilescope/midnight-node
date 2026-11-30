use crate::validators::common::Value;
use crate::validators::helpers::credential_to_bech32_reward_address;
use crate::validators::input_contexts::ValidationInputContext;
use crate::validators::phase_1::errors::{
    Phase1Error, Phase1Warning, ValidationPhase1Error, ValidationPhase1Warning,
};
use crate::validators::validation_result::ValidationResult;
use crate::validators::value::MultiAsset;
use cardano_serialization_lib as csl;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DepositType {
    VotingProposal { amount: i128, index: u32 },
    StakeRegistration { amount: i128, index: u32 },
    DrepRegistration { amount: i128, index: u32 },
    PoolRegistration { amount: i128, index: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RefundType {
    StakeDeregistration {
        amount: i128,
        index: u32,
        reward_address: String,
    },
    DrepDeregistration {
        amount: i128,
        index: u32,
        drep_bech32: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvalidRefund {
    actual_refund: RefundType,
    expected_refund_amount: i128,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputsDecomposition {
    pub total_inputs: Value,
    pub refunds: Vec<RefundType>,
    pub withdrawals: Vec<Withdrawal>,
    pub mints: MultiAsset,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdrawal {
    pub amount: u64,
    pub index: u32,
    pub reward_address: String,
}

impl InputsDecomposition {
    pub fn get_total_sum(&self) -> Value { unreachable!() 












}
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputsDecomposition {
    pub total_output: Value,
    pub deposits: Vec<DepositType>,
    pub burn: MultiAsset,
    pub fees: i128,
    pub donation: i128,
}

impl OutputsDecomposition {
    pub fn get_total_sum(&self) -> Value { unreachable!() 













}
}

pub struct BalanceValidator<'a> {
    pub inputs: InputsDecomposition,
    pub outputs: OutputsDecomposition,

    pub total_full_input: Value,
    pub total_full_output: Value,

    pub validation_input_context: &'a ValidationInputContext,
    pub treasury_value: Option<u64>,
}

impl<'a> BalanceValidator<'a> {
    pub fn new(
        tx_body: &csl::TransactionBody,
        validation_input_context: &'a ValidationInputContext,
    ) -> Self { unreachable!() 












































}

    pub fn validate(&self) -> ValidationResult { unreachable!() 








































}

    fn validate_withdrawals_balance(&self) -> ValidationResult { unreachable!() 
















































}

    fn validate_deposits(&self) -> ValidationResult { unreachable!() 





































































}

    fn validate_refunds(&self) -> ValidationResult { unreachable!() 








































































}
}

fn calculate_total_inputs(
    tx_body: &csl::TransactionBody,
    validation_input_context: &ValidationInputContext,
) -> Value { unreachable!() 













}

fn calculate_deposits_and_refunds(
    tx_body: &csl::TransactionBody,
    validation_input_context: &ValidationInputContext,
) -> (Vec<RefundType>, Vec<DepositType>) { unreachable!() 








































































































































}

fn get_withdrawals(tx_body: &csl::TransactionBody) -> Vec<Withdrawal> { unreachable!() 























}

fn calculate_mints(tx_body: &csl::TransactionBody) -> MultiAsset { unreachable!() 





}

fn calculate_total_output(tx_body: &csl::TransactionBody) -> Value { unreachable!() 





}

fn calculate_burn(tx_body: &csl::TransactionBody) -> MultiAsset { unreachable!() 






}

fn get_donation(tx_body: &csl::TransactionBody) -> i128 { unreachable!() 






}
fn calculate_voting_proposals_deposits(tx_body: &csl::TransactionBody) -> Vec<DepositType> { unreachable!() 














}
