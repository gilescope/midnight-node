use crate::*;

// The first element is the cost model, which is an array of 166 operations costs, ordered by asc operaion names.
// The second value is the pre-calculated `language_views_encoding` value required for the script hash creation.
// The cost-model values are taken from the genesis block - https://github.com/input-output-hk/cardano-node/blob/master/configuration/cardano/mainnet-alonzo-genesis.json#L26-L195
// The keys on the genesis block object (operation names) are sorted plain alphabetically.

#[allow(dead_code)]
pub(crate) struct TxBuilderConstants();

#[allow(dead_code)]
impl TxBuilderConstants {

    pub(crate) fn plutus_default_cost_models() -> Costmdls { unreachable!() 

}

    pub(crate) fn plutus_alonzo_cost_models() -> Costmdls { unreachable!() 



















}

    pub(crate) fn plutus_vasil_cost_models() -> Costmdls { unreachable!() 



































}

    pub(crate) fn plutus_conway_cost_models() -> Costmdls { unreachable!() 





























































}
}
