use super::maestro::Maestro;
use crate::models::{
    common::BasicResponse,
    general::{ChainTip, EraSummaries, ProtocolParameters},
};
use std::error::Error;

impl Maestro {
    pub async fn chain_tip(&self) -> Result<ChainTip, Box<dyn Error>> { unreachable!() 




}

    pub async fn era_history(&self) -> Result<EraSummaries, Box<dyn Error>> { unreachable!() 




}

    pub async fn protocol_parameters(&self) -> Result<ProtocolParameters, Box<dyn Error>> { unreachable!() 





}

    pub async fn block_chain_start_time(&self) -> Result<BasicResponse, Box<dyn Error>> { unreachable!() 





}
}
