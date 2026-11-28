use super::maestro::Maestro;
use crate::{
    models::pools::{
        PoolMintedBlocks, RegisteredPools, StakePoolDelegatorHistory, StakePoolDelegators,
        StakePoolHistory, StakePoolInformation, StakePoolMetadata, StakePoolRelays,
        StakePoolUpdates,
    },
    utils::Parameters,
};
use std::error::Error;

impl Maestro {
    pub async fn list_of_registered_pools(
        &self,
        params: Option<Parameters>,
    ) -> Result<RegisteredPools, Box<dyn Error>> { unreachable!() 






}

    pub async fn stake_pool_minted_blocks(
        &self,
        pool_id: &str,
        params: Option<Parameters>,
    ) -> Result<PoolMintedBlocks, Box<dyn Error>> { unreachable!() 






}

    pub async fn stake_pool_delegators(
        &self,
        pool_id: &str,
        params: Option<Parameters>,
    ) -> Result<StakePoolDelegators, Box<dyn Error>> { unreachable!() 






}

    pub async fn stake_pool_history(
        &self,
        pool_id: &str,
        params: Option<Parameters>,
    ) -> Result<StakePoolHistory, Box<dyn Error>> { unreachable!() 






}

    pub async fn stake_pool_information(
        &self,
        pool_id: &str,
    ) -> Result<StakePoolInformation, Box<dyn Error>> { unreachable!() 





}

    pub async fn stake_pool_metadata(
        &self,
        pool_id: &str,
    ) -> Result<StakePoolMetadata, Box<dyn Error>> { unreachable!() 





}

    pub async fn stake_pool_relays(
        &self,
        pool_id: &str,
    ) -> Result<StakePoolRelays, Box<dyn Error>> { unreachable!() 





}

    pub async fn stake_pool_updates(
        &self,
        pool_id: &str,
    ) -> Result<StakePoolUpdates, Box<dyn Error>> { unreachable!() 





}

    pub async fn stake_pool_delegator_history(
        &self,
        pool_id: &str,
        epoch_no: i64,
        params: Option<Parameters>,
    ) -> Result<StakePoolDelegatorHistory, Box<dyn Error>> { unreachable!() 









}
}
