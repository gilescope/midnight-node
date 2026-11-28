use super::maestro::Maestro;
use crate::models::epochs::EpochResp;
use std::error::Error;

impl Maestro {
    pub async fn current_epoch(&self) -> Result<EpochResp, Box<dyn Error>> { unreachable!() 





}

    pub async fn specific_epoch(&self, epoch_no: i32) -> Result<EpochResp, Box<dyn Error>> { unreachable!() 





}
}
