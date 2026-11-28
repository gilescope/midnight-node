mod certificates;
mod change_address;
mod change_datum;
mod collaterals;
mod context;
mod inputs;
mod metadata;
mod mints;
mod outputs;
mod parsable;
mod reference_inputs;
mod required_signatures;
mod static_methods;
mod utxo_converter;
mod validity_range;
mod votes;
mod withdrawals;

use crate::tx_parser::context::ParserContext;
use cardano_serialization_lib::{self as csl};
use serde::{Deserialize, Serialize};
use whisky_common::*;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CSLParser {
    pub tx_body: TxBuilderBody,
    pub csl_tx_body: csl::TransactionBody,
    pub csl_witness_set: csl::TransactionWitnessSet,
    pub csl_aux_data: Option<csl::AuxiliaryData>,
    pub context: ParserContext,
    pub tx_hex: String,
    pub tx_hash: String,
}

impl CSLParser {
    pub fn new() -> CSLParser {
        CSLParser {
            tx_body: TxBuilderBody::new(),
            csl_tx_body: csl::TransactionBody::new_tx_body(
                &csl::TransactionInputs::new(),
                &csl::TransactionOutputs::new(),
                &csl::Coin::zero(),
            ),
            csl_witness_set: csl::TransactionWitnessSet::new(),
            csl_aux_data: None,
            context: ParserContext::new(),
            tx_hex: "".to_string(),
            tx_hash: "".to_string(),
        }
    }

    pub fn new_with_body(tx_hex: &str) -> Result<CSLParser, WError> { unreachable!() 































}

    pub fn parse(&mut self, tx_hex: &str, resolved_utxos: &[UTxO]) -> Result<&mut Self, WError> { unreachable!() 















































































}
}
