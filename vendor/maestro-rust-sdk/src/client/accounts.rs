use super::maestro::Maestro;
use crate::{
    models::accounts::{
        AccountAddresses, AccountAssets, StakeAccountHistory, StakeAccountInformation,
        StakeAccountRewards, StakeAccountUpdates,
    },
    utils::Parameters,
};
use std::error::Error;

impl Maestro {
    pub async fn account_addresses(
        &self,
        stake_addr: &str,
        params: Option<Parameters>,
    ) -> Result<AccountAddresses, Box<dyn Error>> { unreachable!() 






}

    pub async fn account_assets(
        &self,
        stake_addr: &str,
        params: Option<Parameters>,
    ) -> Result<AccountAssets, Box<dyn Error>> { unreachable!() 






}

    pub async fn stake_account_history(
        &self,
        stake_addr: &str,
        params: Option<Parameters>,
    ) -> Result<StakeAccountHistory, Box<dyn Error>> { unreachable!() 






}

    pub async fn stake_account_information(
        &self,
        stake_addr: &str,
    ) -> Result<StakeAccountInformation, Box<dyn Error>> { unreachable!() 





}

    pub async fn stake_account_rewards(
        &self,
        stake_addr: &str,
        params: Option<Parameters>,
    ) -> Result<StakeAccountRewards, Box<dyn Error>> { unreachable!() 






}

    pub async fn stake_account_updates(
        &self,
        stake_addr: &str,
        params: Option<Parameters>,
    ) -> Result<StakeAccountUpdates, Box<dyn Error>> { unreachable!() 






}
}
