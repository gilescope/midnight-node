use pallas_primitives::{alonzo, babbage, conway};
use pallas_traverse as trv;
use utxorpc_spec::utxorpc::v1alpha::cardano as u5c;

use crate::{LedgerContext, Mapper};

impl<C: LedgerContext> Mapper<C> {
    pub fn map_alonzo_compatible_cert(
        &self,
        x: &pallas_primitives::alonzo::Certificate,
        tx: &trv::MultiEraTx,
        order: u32,
    ) -> u5c::Certificate { unreachable!() 



























































































}

    pub fn map_drep(&self, x: &conway::DRep) -> u5c::DRep { unreachable!() 








}

    pub fn map_conway_cert(
        &self,
        x: &conway::Certificate,
        tx: &trv::MultiEraTx,
        order: u32,
    ) -> u5c::Certificate { unreachable!() 




























































































































































}

    pub fn map_cert(
        &self,
        x: &trv::MultiEraCert,
        tx: &trv::MultiEraTx,
        order: u32,
    ) -> Option<u5c::Certificate> { unreachable!() 







}
}
