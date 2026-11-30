use super::cbor_calculator::CborCalculator;
use super::indexes::{AssetIndex, PolicyIndex, UtxoIndex};
use super::utxo_stat::UtxosStat;
use crate::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
struct IntermediatePolicyState {
    assets: HashSet<AssetIndex>,
    total_size: usize,
}

impl IntermediatePolicyState {
    fn new() -> Self { unreachable!() 




}

    pub(super) fn add_asset(
        &mut self,
        asset_index: &AssetIndex,
        size: usize,
        coin_size: usize,
    ) -> usize { unreachable!() 











}
}

#[derive(Clone)]
pub(super) struct IntermediateOutputValue {
    multi_asset: HashMap<PolicyIndex, IntermediatePolicyState>,
    total_size: usize,
}

impl IntermediateOutputValue {
    pub(super) fn new() -> Self { unreachable!() 




}

    pub(super) fn set_coin(&mut self, coin: &Coin) -> usize { unreachable!() 


}

    pub(super) fn add_asset(
        &mut self,
        policy_index: &PolicyIndex,
        asset_index: &AssetIndex,
        policy_size: usize,
        asset_size: usize,
        coin_size: usize,
    ) -> usize { unreachable!() 





















}

    pub(super) fn is_empty(&self) -> bool { unreachable!() 





}
}

#[derive(Clone)]
pub(super) struct AssetsCalculator {
    assets_name_sizes: Vec<usize>,
    policy_size: usize,
    utxo_stat: UtxosStat,
}

impl AssetsCalculator {
    pub(super) fn new(utxo_stat: UtxosStat, assets_name_sizes: Vec<usize>) -> Self { unreachable!() 








}

    pub(super) fn calc_value_size(
        &self,
        coin: &Coin,
        grouped_assets: &HashMap<PolicyIndex, HashSet<AssetIndex>>,
        utxos: &HashSet<UtxoIndex>,
        assets_amounts: &Vec<HashMap<UtxoIndex, Coin>>,
    ) -> Result<usize, JsError> { unreachable!() 























}

    pub(super) fn add_asset_to_intermediate_value(
        &self,
        intermediate_value: &mut IntermediateOutputValue,
        asset_index: &AssetIndex,
        policy_index: &PolicyIndex,
    ) -> usize { unreachable!() 







}

    pub(super) fn build_intermediate_value(
        &self,
        assets_ids: &HashSet<AssetIndex>,
        asset_to_policy: &HashMap<AssetIndex, PolicyIndex>,
    ) -> IntermediateOutputValue { unreachable!() 















}

    pub(super) fn build_empty_intermediate_value(&self) -> IntermediateOutputValue { unreachable!() 



}
}
