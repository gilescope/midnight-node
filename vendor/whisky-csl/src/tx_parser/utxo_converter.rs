use whisky_common::{
    DatumSource, InlineDatumSource, PubKeyTxIn, RefTxIn, ScriptSource, ScriptTxIn,
    ScriptTxInParameter, SimpleScriptTxIn, SimpleScriptTxInParameter, TxIn, TxInParameter, UTxO,
    WError,
};

use cardano_serialization_lib as csl;

use super::context::{ParserContext, RedeemerIndex, Script};

pub fn utxo_to_ref_tx_in(
    tx_input: &csl::TransactionInput,
    context: &ParserContext,
) -> Result<RefTxIn, WError> { unreachable!() 
















}

pub fn utxo_to_pub_key_tx_in(
    tx_input: &csl::TransactionInput,
    context: &ParserContext,
) -> Result<PubKeyTxIn, WError> { unreachable!() 















}

pub fn utxo_to_tx_in(
    tx_input: &csl::TransactionInput,
    context: &ParserContext,
    index: usize,
) -> Result<TxIn, WError> { unreachable!() 

































































































}

fn get_datum_for_output(utxo: &UTxO, context: &ParserContext) -> Option<DatumSource> { unreachable!() 










}
