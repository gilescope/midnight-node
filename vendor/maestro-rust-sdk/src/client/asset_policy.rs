use super::maestro::Maestro;
use crate::{
    models::asset_policy::{
        AccountsHoldingPolicy, AddressesHoldingPolicy, PolicyInformation, PolicyTransactions,
        UtxosContainingPolicy,
    },
    utils,
};
use std::error::Error;

impl Maestro {
    pub async fn accounts_holding_policy(
        &self,
        policy: &str,
        params: Option<utils::Parameters>,
    ) -> Result<AccountsHoldingPolicy, Box<dyn Error>> { unreachable!() 





}

    pub async fn addresses_holding_policy(
        &self,
        policy: &str,
        params: Option<utils::Parameters>,
    ) -> Result<AddressesHoldingPolicy, Box<dyn Error>> { unreachable!() 





}

    pub async fn specific_policy_informations(
        &self,
        policy: &str,
        params: Option<utils::Parameters>,
    ) -> Result<PolicyInformation, Box<dyn Error>> { unreachable!() 





}

    pub async fn transactions_moving_policy(
        &self,
        policy: &str,
        params: Option<utils::Parameters>,
    ) -> Result<PolicyTransactions, Box<dyn Error>> { unreachable!() 





}

    pub async fn utxos_containing_policy(
        &self,
        policy: &str,
        params: Option<utils::Parameters>,
    ) -> Result<UtxosContainingPolicy, Box<dyn Error>> { unreachable!() 





}
}
