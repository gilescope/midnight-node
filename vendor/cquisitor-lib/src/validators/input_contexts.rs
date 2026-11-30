use crate::{
    common::{TxInput, UTxO},
    validators::common::{GovernanceActionId, GovernanceActionType, NetworkType},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;

use super::{common::LocalCredential, protocol_params::ProtocolParameters};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct NecessaryInputData {
    pub utxos: Vec<TxInput>,
    pub accounts: Vec<String>,
    pub pools: Vec<String>,
    pub d_reps: Vec<String>,
    pub gov_actions: Vec<GovernanceActionId>,
    pub last_enacted_gov_action: Vec<GovernanceActionType>,
    pub committee_members_cold: Vec<LocalCredential>,
    pub committee_members_hot: Vec<LocalCredential>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GovActionInputContext {
    pub action_id: GovernanceActionId,
    pub action_type: GovernanceActionType,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DrepInputContext {
    pub bech32_drep: String,
    pub is_registered: bool,
    pub payed_deposit: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccountInputContext {
    pub bech32_address: String,
    pub is_registered: bool,
    pub payed_deposit: Option<u64>,
    pub delegated_to_drep: Option<String>,
    pub delegated_to_pool: Option<String>,
    pub balance: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PoolInputContext {
    pub pool_id: String,
    pub is_registered: bool,
    pub retirement_epoch: Option<u64>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct UtxoInputContext {
    pub utxo: UTxO,
    pub is_spent: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CommitteeInputContext {
    pub committee_member_cold: LocalCredential,
    pub committee_member_hot: Option<LocalCredential>,
    pub is_resigned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ValidationInputContext {
    pub utxo_set: Vec<UtxoInputContext>,
    pub protocol_parameters: ProtocolParameters,
    pub slot: u64,
    pub account_contexts: Vec<AccountInputContext>,
    pub drep_contexts: Vec<DrepInputContext>,
    pub pool_contexts: Vec<PoolInputContext>,
    pub gov_action_contexts: Vec<GovActionInputContext>,
    pub last_enacted_gov_action: Vec<GovActionInputContext>,
    pub current_committee_members: Vec<CommitteeInputContext>,
    pub potential_committee_members: Vec<CommitteeInputContext>,
    pub treasury_value: u64,
    pub network_type: NetworkType,
}

impl ValidationInputContext {
    pub fn new(
        utxo_set: Vec<UtxoInputContext>,
        protocol_parameters: ProtocolParameters,
        slot: u64,
        account_contexts: Vec<AccountInputContext>,
        drep_contexts: Vec<DrepInputContext>,
        pool_contexts: Vec<PoolInputContext>,
        gov_action_contexts: Vec<GovActionInputContext>,
        last_enacted_gov_action: Vec<GovActionInputContext>,
        treasury_value: u64,
        network_type: NetworkType,
        current_committee_members: Vec<CommitteeInputContext>,
        potential_committee_members: Vec<CommitteeInputContext>,
    ) -> Self { unreachable!() 














}

    pub fn find_utxo(&self, tx_hash: String, tx_index: u32) -> Option<&UtxoInputContext> { unreachable!() 



}

    pub fn find_account_context(&self, bech32_address: &String) -> Option<&AccountInputContext> { unreachable!() 



}

    pub fn find_drep_context(&self, bech32_drep: &String) -> Option<&DrepInputContext> { unreachable!() 



}

    pub fn find_pool_context(&self, pool_id: &String) -> Option<&PoolInputContext> { unreachable!() 



}

    pub fn find_gov_action_context(
        &self,
        action_id: GovernanceActionId,
    ) -> Option<&GovActionInputContext> { unreachable!() 



}

    pub fn find_last_enacted_gov_action(
        &self,
        action_type: GovernanceActionType,
    ) -> Option<&GovActionInputContext> { unreachable!() 



}

    pub fn find_current_committee_member_by_cold_credential(
        &self,
        credential: &LocalCredential,
    ) -> Option<&CommitteeInputContext> { unreachable!() 



}

    pub fn find_potential_committee_member_by_cold_credential(
        &self,
        credential: &LocalCredential,
    ) -> Option<&CommitteeInputContext> { unreachable!() 



}

    pub fn find_current_committee_member_by_hot_credential(
        &self,
        credential: &LocalCredential,
    ) -> Option<&CommitteeInputContext> { unreachable!() 




}

    pub fn find_potential_committee_member_by_hot_credential(
        &self,
        credential: &LocalCredential,
    ) -> Option<&CommitteeInputContext> { unreachable!() 




}
}
