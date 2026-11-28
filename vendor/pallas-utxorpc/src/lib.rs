use std::{collections::HashMap, ops::Deref};

use pallas_codec::utils::KeyValuePairs;
use pallas_crypto::hash::Hash;
use pallas_primitives::{alonzo, babbage, conway};
use pallas_traverse as trv;

use prost_types::FieldMask;
use trv::OriginalHash;

pub use utxorpc_spec::utxorpc::v1alpha as spec;

use utxorpc_spec::utxorpc::v1alpha::cardano as u5c;

mod certs;
mod params;

pub type TxHash = Hash<32>;
pub type TxoIndex = u32;
pub type TxoRef = (TxHash, TxoIndex);
pub type Cbor = Vec<u8>;
pub type EraCbor = (trv::Era, Cbor);
pub type UtxoMap = HashMap<TxoRef, EraCbor>;

pub trait LedgerContext: Clone {
    fn get_utxos(&self, refs: &[TxoRef]) -> Option<UtxoMap>;
}

#[derive(Default, Clone)]
pub struct Mapper<C: LedgerContext> {
    ledger: Option<C>,
    _mask: FieldMask,
}

impl<C: LedgerContext> Mapper<C> {
    pub fn new(ledger: C) -> Self { unreachable!() 




}

    /// Creates a clone of this mapper using a custom field mask
    pub fn masked(&self, mask: FieldMask) -> Self { unreachable!() 




}
}

impl<C: LedgerContext> Mapper<C> {
    pub fn map_purpose(&self, x: &conway::RedeemerTag) -> u5c::RedeemerPurpose { unreachable!() 








}

    pub fn map_redeemer(&self, x: &trv::MultiEraRedeemer) -> u5c::Redeemer { unreachable!() 










}

    fn decode_resolved_utxo(
        &self,
        resolved: &Option<UtxoMap>,
        input: &trv::MultiEraInput,
    ) -> Option<u5c::TxOutput> { unreachable!() 









}

    pub fn map_tx_input(
        &self,
        input: &trv::MultiEraInput,
        tx: &trv::MultiEraTx,
        // lexicographical order of the input we're mapping
        order: u32,
        resolved: &Option<UtxoMap>,
    ) -> u5c::TxInput { unreachable!() 






}

    pub fn map_tx_reference_input(
        &self,
        input: &trv::MultiEraInput,
        resolved: &Option<UtxoMap>,
    ) -> u5c::TxInput { unreachable!() 






}

    pub fn map_tx_collateral(
        &self,
        input: &trv::MultiEraInput,
        resolved: &Option<UtxoMap>,
    ) -> u5c::TxInput { unreachable!() 






}

    pub fn map_tx_datum(&self, x: &trv::MultiEraOutput) -> u5c::Datum { unreachable!() 















}

    pub fn map_tx_output(&self, x: &trv::MultiEraOutput) -> u5c::TxOutput { unreachable!() 

































}

    pub fn map_stake_credential(&self, x: &babbage::StakeCredential) -> u5c::StakeCredential { unreachable!() 












}

    pub fn map_relay(&self, x: &alonzo::Relay) -> u5c::Relay { unreachable!() 





















}

    pub fn map_withdrawals(
        &self,
        x: &(&[u8], u64),
        tx: &trv::MultiEraTx,
        order: u32,
    ) -> u5c::Withdrawal { unreachable!() 







}

    pub fn map_asset(&self, x: &trv::MultiEraAsset) -> u5c::Asset { unreachable!() 





}

    pub fn map_policy_assets(&self, x: &trv::MultiEraPolicyAssets) -> u5c::Multiasset { unreachable!() 





}

    pub fn map_vkey_witness(&self, x: &alonzo::VKeyWitness) -> u5c::VKeyWitness { unreachable!() 




}

    pub fn map_native_script(x: &alonzo::NativeScript) -> u5c::NativeScript { unreachable!() 































}

    fn collect_all_scripts(&self, tx: &trv::MultiEraTx) -> Vec<u5c::Script> { unreachable!() 

























}

    pub fn map_plutus_constr(&self, x: &alonzo::Constr<alonzo::PlutusData>) -> u5c::Constr { unreachable!() 





}

    pub fn map_plutus_map(
        &self,
        x: &KeyValuePairs<alonzo::PlutusData, alonzo::PlutusData>,
    ) -> u5c::PlutusDataMap { unreachable!() 









}

    pub fn map_plutus_array(&self, x: &[alonzo::PlutusData]) -> u5c::PlutusDataArray { unreachable!() 



}

    pub fn map_plutus_bigint(&self, x: &alonzo::BigInt) -> u5c::BigInt { unreachable!() 













}

    pub fn map_plutus_datum(&self, x: &alonzo::PlutusData) -> u5c::PlutusData { unreachable!() 





















}

    pub fn map_metadatum(x: &alonzo::Metadatum) -> u5c::Metadatum { unreachable!() 























}

    pub fn map_metadata(&self, label: u64, datum: &alonzo::Metadatum) -> u5c::Metadata { unreachable!() 




}

    fn collect_all_aux_scripts(&self, tx: &trv::MultiEraTx) -> Vec<u5c::Script> { unreachable!() 



















}

    fn find_related_inputs(&self, tx: &trv::MultiEraTx) -> Vec<TxoRef> { unreachable!() 
















}

    pub fn map_tx(&self, tx: &trv::MultiEraTx) -> u5c::Tx { unreachable!() 























































































}

    pub fn map_block(&self, block: &trv::MultiEraBlock) -> u5c::Block { unreachable!() 












}

    pub fn map_block_cbor(&self, raw: &[u8]) -> u5c::Block { unreachable!() 


}
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[derive(Clone)]
    struct NoLedger;

    impl LedgerContext for NoLedger {
        fn get_utxos(&self, _refs: &[TxoRef]) -> Option<UtxoMap> {
            None
        }
    }

    #[test]
    fn snapshot() {
        let test_blocks = [include_str!("../../test_data/u5c1.block")];
        let test_snapshots = [include_str!("../../test_data/u5c1.json")];

        let mapper = Mapper::new(NoLedger);

        for (block_str, json_str) in test_blocks.iter().zip(test_snapshots) {
            let cbor = hex::decode(block_str).unwrap();
            let block = pallas_traverse::MultiEraBlock::decode(&cbor).unwrap();
            let current = serde_json::json!(mapper.map_block(&block));

            // un-comment the following to generate a new snapshot

            // std::fs::write(
            //     "new_snapshot.json",
            //     serde_json::to_string_pretty(&current).unwrap(),
            // )
            // .unwrap();

            let expected: serde_json::Value = serde_json::from_str(json_str).unwrap();

            assert_eq!(expected, current)
        }
    }
}
