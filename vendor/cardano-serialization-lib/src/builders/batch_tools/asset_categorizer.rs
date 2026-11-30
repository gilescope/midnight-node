use super::assets_calculator::AssetsCalculator;
use super::cbor_calculator::CborCalculator;
use super::indexes::{AssetIndex, PlaneAssetId, PolicyIndex, UtxoIndex};
use super::utxo_stat::UtxosStat;
use crate::builders::batch_tools::proposals::{TxOutputProposal, TxProposal};
use crate::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub(crate) struct TxProposalChanges {
    tx_proposal: TxProposal,
    makes_new_outputs: bool,
    asset_utxo: Vec<UtxoIndex>,
    ada_utxos: Vec<UtxoIndex>,
}

impl TxProposalChanges {
    pub(crate) fn new(tx_proposal: TxProposal, makes_new_outputs: bool) -> Self { unreachable!() 






}
}

pub struct AssetCategorizer {
    address: Address,
    config: TransactionBuilderConfig,
    assets: Vec<PlaneAssetId>,
    policies: Vec<PolicyID>,
    assets_calculator: AssetsCalculator,
    assets_amounts: Vec<HashMap<UtxoIndex, Coin>>,
    assets_counts: Vec<(AssetIndex, usize)>,
    utxos_ada: Vec<Coin>,
    addresses: Vec<Address>,

    //assets and utoxs that can be used
    free_utxo_to_assets: HashMap<UtxoIndex, HashSet<AssetIndex>>,
    free_asset_to_utxos: HashMap<AssetIndex, HashSet<UtxoIndex>>,

    asset_to_policy: HashMap<AssetIndex, PolicyIndex>,
    policy_to_asset: HashMap<PolicyIndex, HashSet<AssetIndex>>,
    inputs_sizes: Vec<usize>,

    free_ada_utxos: Vec<(UtxoIndex, Coin)>,
    //utxos_with_ada_overhead: Vec<(UtxoIndex, Coin)>,
    output_size: usize,
}

impl AssetCategorizer {
    pub(crate) fn new(
        config: &TransactionBuilderConfig,
        utxos: &TransactionUnspentOutputs,
        address: &Address,
    ) -> Result<Self, JsError> { unreachable!() 




































































































































}

    pub(crate) fn has_assets(&self) -> bool { unreachable!() 

}

    pub(crate) fn has_ada(&self) -> bool { unreachable!() 

}

    pub(crate) fn build_value(
        &self,
        used_utxos: &HashSet<UtxoIndex>,
        tx_output_proposal: &TxOutputProposal,
    ) -> Result<Value, JsError> { unreachable!() 























}

    pub(crate) fn try_append_next_utxos(
        &mut self,
        tx_proposal: &TxProposal,
    ) -> Result<Option<TxProposal>, JsError> { unreachable!() 




















}

    pub(crate) fn try_append_next_asset_utxos(
        &self,
        tx_proposal: &TxProposal,
    ) -> Result<Option<TxProposalChanges>, JsError> { unreachable!() 















}

    fn try_append_pure_ada_utxo(
        &self,
        tx_proposal: &TxProposal,
    ) -> Result<Option<TxProposalChanges>, JsError> { unreachable!() 









































}

    fn get_inputs_sizes(utoxs: &TransactionUnspentOutputs) -> Vec<usize> { unreachable!() 






}

    fn get_asset_intersections(
        &self,
        used_assets: &HashSet<AssetIndex>,
    ) -> Vec<(AssetIndex, usize)> { unreachable!() 







}

    fn get_policy_intersections(
        &self,
        used_assets: &HashSet<AssetIndex>,
    ) -> Vec<(AssetIndex, usize)> { unreachable!() 















}

    fn prototype_append(
        &self,
        tx_proposal: &TxProposal,
        utxo: &UtxoIndex,
    ) -> Result<Option<TxProposalChanges>, JsError> { unreachable!() 




























































}

    fn add_assets_to_proposal_output(
        &self,
        create_new: bool,
        tx_proposal: &mut TxProposal,
        assets: &HashSet<AssetIndex>,
    ) -> Result<Option<HashSet<AssetIndex>>, JsError> { unreachable!() 

















































}

    pub(crate) fn set_min_ada_for_tx(
        &self,
        tx_proposal: &mut TxProposal,
    ) -> Result<usize, JsError> { unreachable!() 





}

    fn recalculate_outputs(&self, tx_proposal: &mut TxProposal) -> Result<(), JsError> { unreachable!() 










}

    pub(super) fn get_tx_proposal_size(&self, tx_proposal: &TxProposal, with_fee: bool) -> usize { unreachable!() 




















}

    fn get_next_pure_ada_utxo(&self) -> Option<&(UtxoIndex, Coin)> { unreachable!() 

}

    fn get_next_pure_ada_utxo_by_amount(
        &self,
        need_ada: &Coin,
        ignore_list: &HashSet<UtxoIndex>,
    ) -> Result<Vec<(UtxoIndex, Coin)>, JsError> { unreachable!() 




















}

    fn make_candidate(
        &self,
        assets: &Vec<(AssetIndex, usize)>,
        tx_propoasl: &TxProposal,
        choose_first: bool,
    ) -> Result<Option<TxProposalChanges>, JsError> { unreachable!() 





















}

    fn estimate_output_cost(
        &self,
        used_utoxs: &HashSet<UtxoIndex>,
        output_proposal: &TxOutputProposal,
    ) -> Result<(Coin, usize), JsError> { unreachable!() 













}

    pub(crate) fn estimate_fee(&self, tx_proposal: &TxProposal) -> Result<(Coin, usize), JsError> { unreachable!() 













}

    fn remove_assets_utxo(&mut self, utxo: &UtxoIndex) { unreachable!() 











}

    fn remove_pure_ada_utxo(&mut self, utxo: &UtxoIndex) { unreachable!() 





}

    fn calc_utxo_output_overhead(
        address: &Address,
        value: &Value,
        cfg: &TransactionBuilderConfig,
    ) -> Result<Coin, JsError> { unreachable!() 




}
}
