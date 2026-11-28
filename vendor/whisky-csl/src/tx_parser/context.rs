use cardano_serialization_lib::{self as csl};
use pallas_codec::minicbor::data::Tag;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use whisky_common::{
    DatumSource, InlineDatumSource, InlineScriptSource, InlineSimpleScriptSource,
    LanguageVersion, ProvidedScriptSource, ProvidedSimpleScriptSource,
    Redeemer, UTxO, UtxoInput, WError,
};

use pallas_codec::minicbor::Encoder;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScriptWitness {
    pub datums: HashMap<String, DatumSource>,
    pub redeemers: HashMap<RedeemerIndex, Redeemer>,
    pub scripts: HashMap<csl::ScriptHash, Script>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParserContext {
    pub resolved_utxos: HashMap<csl::TransactionInput, UTxO>,
    pub script_witness: ScriptWitness,
}

impl ParserContext {
    pub fn new() -> Self {
        Self {
            resolved_utxos: HashMap::new(),
            script_witness: ScriptWitness {
                datums: HashMap::new(),
                redeemers: HashMap::new(),
                scripts: HashMap::new(),
            },
        }
    }

    pub fn fill_resolved_utxos(
        &mut self,
        tx_body: &csl::TransactionBody,
        resolved_utxos: &[UTxO],
    ) -> Result<(), String> { unreachable!() 



































}

    pub fn collect_script_witnesses_from_tx_witnesses_set(
        &mut self,
        tx_witnesses_set: csl::TransactionWitnessSet,
    ) -> Result<(), String> { unreachable!() 































































}

    pub fn collect_script_witnesses_from_tx_body(
        &mut self,
        tx_body: csl::TransactionBody,
    ) -> Result<(), WError> { unreachable!() 


































}
}

impl ScriptWitness {
    pub fn new() -> Self { unreachable!() 





}

    pub fn extend(&mut self, other: ScriptWitness) { unreachable!() 



}
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RedeemerIndex {
    Spend(usize),
    Mint(usize),
    Cert(usize),
    Reward(usize),
    Vote(usize),
    VotingProposal(usize),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Script {
    ProvidedNative(ProvidedSimpleScriptSource),
    ProvidedPlutus(ProvidedScriptSource),
    ReferencedNative(InlineSimpleScriptSource),
    ReferencedPlutus(InlineScriptSource),
}





































































































































fn csl_language_version_to_language_version(
    language_version: csl::LanguageKind,
) -> LanguageVersion { unreachable!() 





}

fn normalize_script_ref(
    script_ref: &String,
    tx_input: &UtxoInput,
) -> Result<csl::ScriptRef, String> { unreachable!() 





















}
