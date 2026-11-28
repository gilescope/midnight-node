use pallas_codec::minicbor;
use paste::paste;
use std::{borrow::Cow, ops::Deref};

use pallas_primitives::{alonzo, babbage, byron, conway};

macro_rules! param_boilerplate {
    ($name:ident: $type_:ty, [$($variant:tt)*]) => {
        paste! {
            pub fn [<"first_proposed_" $name>](&self) -> Option<$type_> {
                #[allow(unreachable_patterns)]
                match self {
                    $(
                        MultiEraUpdate::$variant(x) => x
                            .proposed_protocol_parameter_updates
                            .first()
                            .and_then(|x| x.1.$name.clone()),
                    )*

                    _ => None,
                }
            }
        }

        paste! {
            pub fn [<"all_proposed_" $name>](&self) -> Vec<$type_> {
                #[allow(unreachable_patterns)]
                match self {
                    $(
                        MultiEraUpdate::$variant(x) => x
                            .proposed_protocol_parameter_updates
                            .iter()
                            .map(|x| x.1.$name.clone())
                            .flatten()
                            .collect::<Vec<_>>(),
                    )*

                    _ => vec![],
                }
            }
        }
    };
}

pub type RationalNumber = alonzo::RationalNumber;
pub type UnitInterval = alonzo::UnitInterval;
pub type Nonce = alonzo::Nonce;
pub type ExUnitPrices = alonzo::ExUnitPrices;
pub type ExUnits = alonzo::ExUnits;
pub type AlonzoCostModels = alonzo::CostModels;
pub type BabbageCostModels = babbage::CostModels;
pub type ConwayCostModels = conway::CostModels;
pub type ProtocolVersion = alonzo::ProtocolVersion;
pub type PoolVotingThresholds = conway::PoolVotingThresholds;
pub type DRepVotingThresholds = conway::DRepVotingThresholds;

use crate::{Era, MultiEraUpdate};

impl<'b> MultiEraUpdate<'b> {
    pub fn decode_for_era(era: Era, cbor: &[u8]) -> Result<Self, minicbor::decode::Error> { unreachable!() 






















}

    pub fn encode(&self) -> Vec<u8> { unreachable!() 







}

    pub fn from_byron(epoch: u64, update: &'b byron::UpProp) -> Self { unreachable!() 

}

    pub fn from_alonzo_compatible(update: &'b alonzo::Update) -> Self { unreachable!() 

}

    pub fn from_babbage(update: &'b babbage::Update) -> Self { unreachable!() 

}

    pub fn as_byron(&self) -> Option<&byron::UpProp> { unreachable!() 




}

    pub fn as_alonzo(&self) -> Option<&alonzo::Update> { unreachable!() 




}

    pub fn as_babbage(&self) -> Option<&babbage::Update> { unreachable!() 




}

    pub fn epoch(&self) -> u64 { unreachable!() 






}

    pub fn byron_proposed_fee_policy(&self) -> Option<byron::TxFeePol> { unreachable!() 






}

    pub fn byron_proposed_max_tx_size(&self) -> Option<u64> { unreachable!() 




}

    pub fn byron_proposed_block_version(&self) -> Option<(u16, u16, u8)> { unreachable!() 




}

    pub fn alonzo_first_proposed_cost_models_for_script_languages(
        &self,
    ) -> Option<AlonzoCostModels> { unreachable!() 







}

    pub fn babbage_first_proposed_cost_models_for_script_languages(
        &self,
    ) -> Option<BabbageCostModels> { unreachable!() 







}

    pub fn conway_first_proposed_cost_models_for_script_languages(
        &self,
    ) -> Option<ConwayCostModels> { unreachable!() 







}

    // remaining params are mostly boilerplate code, so we can just generate them

    param_boilerplate!(minfee_a: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(minfee_b: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(max_block_body_size: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(max_transaction_size: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(max_block_header_size: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(key_deposit: u64, [AlonzoCompatible Babbage]);

    param_boilerplate!(pool_deposit: u64, [AlonzoCompatible Babbage]);

    param_boilerplate!(maximum_epoch: u64, [AlonzoCompatible Babbage]);

    param_boilerplate!(desired_number_of_stake_pools: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(pool_pledge_influence: RationalNumber, [AlonzoCompatible Babbage]);

    param_boilerplate!(expansion_rate: UnitInterval, [AlonzoCompatible Babbage]);

    param_boilerplate!(treasury_growth_rate: UnitInterval, [AlonzoCompatible Babbage]);

    param_boilerplate!(decentralization_constant: UnitInterval, [AlonzoCompatible]);

    param_boilerplate!(extra_entropy: Nonce, [AlonzoCompatible]);

    param_boilerplate!(protocol_version: ProtocolVersion, [AlonzoCompatible Babbage]);

    param_boilerplate!(min_pool_cost: u64, [AlonzoCompatible Babbage]);

    param_boilerplate!(ada_per_utxo_byte: u64, [AlonzoCompatible Babbage]);

    param_boilerplate!(execution_costs: ExUnitPrices, [AlonzoCompatible Babbage]);

    param_boilerplate!(max_tx_ex_units: ExUnits, [AlonzoCompatible Babbage]);

    param_boilerplate!(max_block_ex_units: ExUnits, [AlonzoCompatible Babbage]);

    param_boilerplate!(max_value_size: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(collateral_percentage: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(max_collateral_inputs: u32, [AlonzoCompatible Babbage]);

    param_boilerplate!(pool_voting_thresholds: PoolVotingThresholds, [Conway]);

    param_boilerplate!(drep_voting_thresholds: DRepVotingThresholds, [Conway]);

    param_boilerplate!(min_committee_size: u64, [Conway]);

    param_boilerplate!(committee_term_limit: u64, [Conway]);

    param_boilerplate!(governance_action_validity_period: u64, [Conway]);

    param_boilerplate!(governance_action_deposit: u64, [Conway]);

    param_boilerplate!(drep_deposit: u64, [Conway]);

    param_boilerplate!(drep_inactivity_period: u64, [Conway]);

    param_boilerplate!(minfee_refscript_cost_per_byte: UnitInterval, [Conway]);
}
