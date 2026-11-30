use super::asset_categorizer::AssetCategorizer;
use super::indexes::{AssetIndex, PolicyIndex, UtxoIndex};
use super::witnesses_calculator::WitnessesCalculator;
use crate::serialization::map_names::TxBodyNames;
use crate::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub(crate) struct TxOutputProposal {
    pub(super) used_assets: HashSet<AssetIndex>,
    pub(super) grouped_assets: HashMap<PolicyIndex, HashSet<AssetIndex>>,
    pub(super) address: Address,
    pub(super) min_ada: Coin,
    pub(super) total_ada: Coin,
    pub(super) size: usize,
}

impl TxOutputProposal {
    pub(super) fn new(address: &Address) -> Self { unreachable!() 








}

    pub(super) fn add_ada(&mut self, ada_coins: &Coin) -> Result<(), JsError> { unreachable!() 


}

    pub(super) fn add_asset(&mut self, asset: &AssetIndex, policy_index: &PolicyIndex) { unreachable!() 






}

    pub(super) fn contains_only_ada(&self) -> bool { unreachable!() 

}

    pub(super) fn get_used_assets(&self) -> &HashSet<AssetIndex> { unreachable!() 

}

    pub(super) fn get_total_ada(&self) -> Coin { unreachable!() 

}

    pub(super) fn set_total_ada(&mut self, ada_coins: &Coin) { unreachable!() 

}

    pub(super) fn get_min_ada(&self) -> Coin { unreachable!() 

}

    pub(super) fn set_min_ada(&mut self, min_ada: &Coin) { unreachable!() 

}

    pub(super) fn set_size(&mut self, size: usize) { unreachable!() 

}

    fn create_output(
        &self,
        asset_groups: &AssetCategorizer,
        used_utxos: &HashSet<UtxoIndex>,
    ) -> Result<TransactionOutput, JsError> { unreachable!() 




}
}

#[derive(Clone)]
pub(crate) struct TxProposal {
    pub(super) used_body_fields: HashSet<TxBodyNames>,
    pub(super) tx_output_proposals: Vec<TxOutputProposal>,
    pub(super) used_utoxs: HashSet<UtxoIndex>,
    pub(super) used_assets: HashSet<AssetIndex>,
    pub(super) total_ada: Coin,
    pub(super) fee: Coin,
    pub(super) witnesses_calculator: WitnessesCalculator,
}

impl TxProposal {
    pub(crate) fn new() -> Self { unreachable!() 














}

    pub(super) fn add_new_output(&mut self, address: &Address) { unreachable!() 


}

    pub(super) fn add_asset(&mut self, asset: &AssetIndex, policy_index: &PolicyIndex) { unreachable!() 




}

    pub(super) fn add_utxo(
        &mut self,
        utxo: &UtxoIndex,
        ada_coins: &Coin,
        address: &Address,
    ) -> Result<(), JsError> { unreachable!() 







}

    pub(crate) fn is_empty(&self) -> bool { unreachable!() 

}

    pub(super) fn get_used_assets(&self) -> &HashSet<AssetIndex> { unreachable!() 

}

    pub(super) fn get_outputs(&self) -> &Vec<TxOutputProposal> { unreachable!() 

}

    pub(super) fn get_fee(&self) -> &Coin { unreachable!() 

}

    pub(super) fn set_fee(&mut self, fee: &Coin) { unreachable!() 

}

    pub(super) fn get_total_ada_for_ouputs(&self) -> Result<Coin, JsError> { unreachable!() 




}

    pub(super) fn get_need_ada(&self) -> Result<Coin, JsError> { unreachable!() 




}

    pub(super) fn get_unused_ada(&self) -> Result<Coin, JsError> { unreachable!() 





}

    pub(crate) fn add_last_ada_to_last_output(&mut self) -> Result<(), JsError> { unreachable!() 






}

    pub(crate) fn create_tx(
        &self,
        asset_groups: &AssetCategorizer,
        utxos: &TransactionUnspentOutputs,
    ) -> Result<Transaction, JsError> { unreachable!() 























}
}
