use super::maestro::Maestro;
use crate::models::linear_vesting::{CollectTransaction, LockTransaction, VestingState};
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LockBody {
    pub sender: String,
    pub beneficiary: String,
    pub asset_policy_id: String,
    pub asset_token_name: String,
    pub total_vesting_quantity: i64,
    pub vesting_period_start: i64,
    pub vesting_period_end: i64,
    pub first_unlock_possible_after: i64,
    pub total_installments: i64,
}

impl Maestro {
    pub async fn lock_assets(
        &self,
        lock_body: LockBody,
    ) -> Result<LockTransaction, Box<dyn Error>> { unreachable!() 





}

    pub async fn state_of_vesting_assets(
        &self,
        beneficiary: &str,
    ) -> Result<Vec<VestingState>, Box<dyn Error>> { unreachable!() 





}

    pub async fn collect_assets(
        &self,
        beneficiary: &str,
    ) -> Result<CollectTransaction, Box<dyn Error>> { unreachable!() 





}
}
