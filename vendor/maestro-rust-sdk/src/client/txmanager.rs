use super::maestro::Maestro;
use crate::models::{common::BasicResponse, txmanager::TxManagerState};
use std::error::Error;

impl Maestro {
    pub async fn tx_manager_history(&self) -> Result<Vec<TxManagerState>, Box<dyn Error>> { unreachable!() 





}

    pub async fn tx_manager_submit(&self, cbor: &str) -> Result<BasicResponse, Box<dyn Error>> { unreachable!() 




}

    pub async fn tx_manager_submit_turbo(
        &self,
        cbor: &str,
    ) -> Result<BasicResponse, Box<dyn Error>> { unreachable!() 




}

    pub async fn tx_manager_state(&self, tx_hash: &str) -> Result<TxManagerState, Box<dyn Error>> { unreachable!() 





}
}
