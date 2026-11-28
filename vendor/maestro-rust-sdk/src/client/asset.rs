use super::maestro::Maestro;
use crate::{
    models::asset::{
        AccountsHoldingAsset, AddressesHoldingAsset, AssetInformations, AssetTransactions,
        AssetUpdates, AssetUtxos,
    },
    utils::Parameters,
};
use std::error::Error;

impl Maestro {
    pub async fn accounts_holding_asset(
        &self,
        asset_id: &str,
        params: Option<&Parameters>,
    ) -> Result<AccountsHoldingAsset, Box<dyn Error>> { unreachable!() 






}

    pub async fn address_holding_asset(
        &self,
        asset_id: &str,
        params: Option<&Parameters>,
    ) -> Result<AddressesHoldingAsset, Box<dyn Error>> { unreachable!() 






}

    pub async fn asset(&self, asset_id: &str) -> Result<AssetInformations, Box<dyn Error>> { unreachable!() 





}

    pub async fn asset_transactions(
        &self,
        asset_id: &str,
        params: Option<&Parameters>,
    ) -> Result<AssetTransactions, Box<dyn Error>> { unreachable!() 






}

    pub async fn asset_updates(
        &self,
        asset_id: &str,
        params: Option<&Parameters>,
    ) -> Result<AssetUpdates, Box<dyn Error>> { unreachable!() 






}

    pub async fn asset_utxos(
        &self,
        asset_id: &str,
        params: Option<&Parameters>,
    ) -> Result<AssetUtxos, Box<dyn Error>> { unreachable!() 





}
}
