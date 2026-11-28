use pallas_addresses::Address as PallasAddress;
use pallas_crypto::{
    hash::{Hash, Hasher},
    key::ed25519,
};
use pallas_primitives::{conway, Fragment, NonEmptySet};
use pallas_wallet::PrivateKey;

use std::{collections::HashMap, ops::Deref};

use serde::{Deserialize, Serialize};

use crate::{scriptdata, TxBuilderError};

use super::{
    AssetName, Bytes, Bytes32, Bytes64, DatumBytes, DatumHash, Hash28, PolicyId, PubKeyHash,
    PublicKey, ScriptBytes, ScriptHash, Signature, TransactionStatus, TxHash,
};

// TODO: Don't make wrapper types public
#[derive(Default, Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct StagingTransaction {
    pub version: String,
    pub status: TransactionStatus,
    pub inputs: Option<Vec<Input>>,
    pub reference_inputs: Option<Vec<Input>>,
    pub outputs: Option<Vec<Output>>,
    pub fee: Option<u64>,
    pub mint: Option<MintAssets>,
    pub valid_from_slot: Option<u64>,
    pub invalid_from_slot: Option<u64>,
    pub network_id: Option<u8>,
    pub collateral_inputs: Option<Vec<Input>>,
    pub collateral_output: Option<Output>,
    pub disclosed_signers: Option<Vec<PubKeyHash>>,
    pub scripts: Option<HashMap<ScriptHash, Script>>,
    pub datums: Option<HashMap<DatumHash, DatumBytes>>,
    pub redeemers: Option<Redeemers>,
    pub script_data_hash: Option<Bytes32>,
    pub signature_amount_override: Option<u8>,
    pub change_address: Option<Address>,
    pub language_view: Option<scriptdata::LanguageView>,
    // pub certificates: TODO
    // pub withdrawals: TODO
    // pub updates: TODO
    // pub auxiliary_data: TODO
    // pub phase_2_valid: TODO
}

impl StagingTransaction {
    pub fn new() -> Self { unreachable!() 





}

    pub fn input(mut self, input: Input) -> Self { unreachable!() 




}

    pub fn remove_input(mut self, input: Input) -> Self { unreachable!() 




}

    pub fn reference_input(mut self, input: Input) -> Self { unreachable!() 




}

    pub fn remove_reference_input(mut self, input: Input) -> Self { unreachable!() 




}

    pub fn output(mut self, output: Output) -> Self { unreachable!() 




}

    pub fn remove_output(mut self, index: usize) -> Self { unreachable!() 




}

    pub fn fee(mut self, fee: u64) -> Self { unreachable!() 


}

    pub fn clear_fee(mut self) -> Self { unreachable!() 


}

    pub fn mint_asset(
        mut self,
        policy: Hash<28>,
        name: Vec<u8>,
        amount: i64,
    ) -> Result<Self, TxBuilderError> { unreachable!() 
























}

    pub fn remove_mint_asset(mut self, policy: Hash<28>, name: Vec<u8>) -> Self { unreachable!() 
















}

    pub fn valid_from_slot(mut self, slot: u64) -> Self { unreachable!() 


}

    pub fn clear_valid_from_slot(mut self) -> Self { unreachable!() 


}

    pub fn invalid_from_slot(mut self, slot: u64) -> Self { unreachable!() 


}

    pub fn clear_invalid_from_slot(mut self) -> Self { unreachable!() 


}

    pub fn network_id(mut self, id: u8) -> Self { unreachable!() 


}

    pub fn clear_network_id(mut self) -> Self { unreachable!() 


}

    pub fn collateral_input(mut self, input: Input) -> Self { unreachable!() 




}

    pub fn remove_collateral_input(mut self, input: Input) -> Self { unreachable!() 




}

    pub fn collateral_output(mut self, output: Output) -> Self { unreachable!() 


}

    pub fn clear_collateral_output(mut self) -> Self { unreachable!() 


}

    pub fn disclosed_signer(mut self, pub_key_hash: Hash<28>) -> Self { unreachable!() 




}

    pub fn remove_disclosed_signer(mut self, pub_key_hash: Hash<28>) -> Self { unreachable!() 




}

    pub fn script(mut self, language: ScriptKind, bytes: Vec<u8>) -> Self { unreachable!() 



















}

    pub fn remove_script_by_hash(mut self, script_hash: Hash<28>) -> Self { unreachable!() 






}

    pub fn datum(mut self, datum: Vec<u8>) -> Self { unreachable!() 







}

    pub fn remove_datum(mut self, datum: Vec<u8>) -> Self { unreachable!() 







}

    pub fn remove_datum_by_hash(mut self, datum_hash: Hash<32>) -> Self { unreachable!() 





}

    pub fn language_view(mut self, plutus_version: ScriptKind, cost_model: Vec<i64>) -> Self { unreachable!() 








}

    pub fn add_spend_redeemer(
        mut self,
        input: Input,
        plutus_data: Vec<u8>,
        ex_units: Option<ExUnits>,
    ) -> Self { unreachable!() 










}

    pub fn remove_spend_redeemer(mut self, input: Input) -> Self { unreachable!() 







}

    pub fn add_mint_redeemer(
        mut self,
        policy: Hash<28>,
        plutus_data: Vec<u8>,
        ex_units: Option<ExUnits>,
    ) -> Self { unreachable!() 










}

    pub fn remove_mint_redeemer(mut self, policy: Hash<28>) -> Self { unreachable!() 







}

    pub fn signature_amount_override(mut self, amount: u8) -> Self { unreachable!() 


}

    pub fn clear_signature_amount_override(mut self) -> Self { unreachable!() 


}

    pub fn change_address(mut self, address: PallasAddress) -> Self { unreachable!() 


}

    pub fn clear_change_address(mut self) -> Self { unreachable!() 


}
}

// TODO: Don't want our wrapper types in fields public
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Hash, Clone)]
pub struct Input {
    pub tx_hash: TxHash,
    pub txo_index: u64,
}

impl Input {
    pub fn new(tx_hash: Hash<32>, txo_index: u64) -> Self { unreachable!() 




}
}

// TODO: Don't want our wrapper types in fields public
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct Output {
    pub address: Address,
    pub lovelace: u64,
    pub assets: Option<OutputAssets>,
    pub datum: Option<Datum>,
    pub script: Option<Script>,
}

impl Output {
    pub fn new(address: PallasAddress, lovelace: u64) -> Self { unreachable!() 







}

    pub fn add_asset(
        mut self,
        policy: Hash<28>,
        name: Vec<u8>,
        amount: u64,
    ) -> Result<Self, TxBuilderError> { unreachable!() 

























}

    pub fn set_inline_datum(mut self, plutus_data: Vec<u8>) -> Self { unreachable!() 






}

    pub fn set_datum_hash(mut self, datum_hash: Hash<32>) -> Self { unreachable!() 






}

    pub fn set_inline_script(mut self, language: ScriptKind, bytes: Vec<u8>) -> Self { unreachable!() 






}
}

#[derive(PartialEq, Eq, Debug, Clone, Default)]
pub struct OutputAssets(HashMap<PolicyId, HashMap<AssetName, u64>>);

impl Deref for OutputAssets {
    type Target = HashMap<PolicyId, HashMap<Bytes, u64>>;

    fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl OutputAssets {
    pub fn from_map(map: HashMap<PolicyId, HashMap<Bytes, u64>>) -> Self { unreachable!() 

}
}

#[derive(PartialEq, Eq, Debug, Clone, Default)]
pub struct MintAssets(HashMap<PolicyId, HashMap<AssetName, i64>>);

impl Deref for MintAssets {
    type Target = HashMap<PolicyId, HashMap<Bytes, i64>>;

    fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl MintAssets {
    pub fn new() -> Self { unreachable!() 

}

    pub fn from_map(map: HashMap<PolicyId, HashMap<Bytes, i64>>) -> Self { unreachable!() 

}
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum ScriptKind {
    Native,
    PlutusV1,
    PlutusV2,
    PlutusV3,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct Script {
    pub kind: ScriptKind,
    pub bytes: ScriptBytes,
}

impl Script {
    pub fn new(kind: ScriptKind, bytes: Vec<u8>) -> Self { unreachable!() 




}
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum DatumKind {
    Hash,
    Inline,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct Datum {
    pub kind: DatumKind,
    pub bytes: DatumBytes,
}

#[derive(PartialEq, Eq, Hash, Debug, Clone)]
pub enum RedeemerPurpose {
    Spend(Input),
    Mint(PolicyId),
    // Reward TODO
    // Cert TODO
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct ExUnits {
    pub mem: u64,
    pub steps: u64,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Default, Clone)]
pub struct Redeemers(HashMap<RedeemerPurpose, (Bytes, Option<ExUnits>)>);

impl Deref for Redeemers {
    type Target = HashMap<RedeemerPurpose, (Bytes, Option<ExUnits>)>;

    fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl Redeemers {
    pub fn from_map(map: HashMap<RedeemerPurpose, (Bytes, Option<ExUnits>)>) -> Self { unreachable!() 

}
}

#[derive(PartialEq, Eq, Debug, Clone)]
pub struct Address(pub PallasAddress);

impl Deref for Address {
    type Target = PallasAddress;

    fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl From<PallasAddress> for Address {
    fn from(value: PallasAddress) -> Self { unreachable!() 

}
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum BuilderEra {
    Babbage,
    Conway,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
pub struct BuiltTransaction {
    pub version: String,
    pub era: BuilderEra,
    pub status: TransactionStatus,
    pub tx_hash: TxHash,
    pub tx_bytes: Bytes,
    pub signatures: Option<HashMap<PublicKey, Signature>>,
}

impl BuiltTransaction {
    pub fn sign(mut self, private_key: PrivateKey) -> Result<Self, TxBuilderError> { unreachable!() 












































}

    pub fn add_signature(
        mut self,
        pub_key: ed25519::PublicKey,
        signature: [u8; 64],
    ) -> Result<Self, TxBuilderError> { unreachable!() 








































}

    pub fn remove_signature(mut self, pub_key: ed25519::PublicKey) -> Result<Self, TxBuilderError> { unreachable!() 




































}
}
