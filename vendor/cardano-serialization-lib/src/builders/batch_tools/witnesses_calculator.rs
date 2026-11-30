use crate::builders::batch_tools::cbor_calculator::CborCalculator;
use crate::serialization::map_names::WitnessSetNames;
use crate::*;
use std::collections::HashSet;
use crate::builders::fakes::{fake_raw_key_public, fake_raw_key_sig};
use crate::fakes::fake_bootstrap_witness;

#[derive(Clone)]
pub(super) struct WitnessesCalculator {
    adresses: BTreeSet<Address>,
    vkeys_count: u64,
    boostrap_count: u64,
    bootsraps: Vec<ByronAddress>,
    used_fields: HashSet<WitnessSetNames>,
    total_size: usize,
}

impl WitnessesCalculator {
    pub(super) fn new() -> Self { unreachable!() 








}

    pub(super) fn add_address(&mut self, address: &Address) -> Result<(), JsError> { unreachable!() 































































}

    pub(super) fn get_full_size(&self) -> usize { unreachable!() 

}

    pub(super) fn create_mock_witnesses_set(&self) -> TransactionWitnessSet { unreachable!() 






































}

    fn add_vkey(&mut self) { unreachable!() 
















}

    fn add_boostrap(&mut self, address: &ByronAddress) { unreachable!() 

















}
}
