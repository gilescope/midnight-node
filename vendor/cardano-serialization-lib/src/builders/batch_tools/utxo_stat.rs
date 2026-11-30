use super::indexes::{AssetIndex, PolicyIndex, UtxoIndex};
use crate::{Coin, JsError};
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub(super) struct UtxosStat {
    pub(super) total_policies: usize,
    pub(super) assets_in_policy: HashMap<PolicyIndex, usize>,
    pub(super) coins_in_assets: HashMap<AssetIndex, Coin>,
    pub(super) ada_coins: Coin,
}

impl UtxosStat {
    pub(super) fn new(
        total_ada: &Coin,
        policy_to_asset: &HashMap<PolicyIndex, HashSet<AssetIndex>>,
        amounts: &Vec<HashMap<UtxoIndex, Coin>>,
    ) -> Result<Self, JsError> { unreachable!() 






























}
}
