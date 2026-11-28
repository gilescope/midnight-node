use super::CSLParser;
use crate::csl;
use crate::tx_parser::context::{ParserContext, RedeemerIndex, Script};
use whisky_common::{
    MintItem, MintParameter, ScriptMint, ScriptSource, SimpleScriptMint, SimpleScriptSource, WError,
};

impl CSLParser {
    pub fn get_mints(&self) -> &Vec<MintItem> { unreachable!() 

}

    pub(super) fn extract_mints(&mut self) -> Result<(), WError> { unreachable!() 







}
}

pub fn csl_mint_to_mint_item(
    mint: &csl::Mint,
    context: &ParserContext,
) -> Result<Vec<MintItem>, WError> { unreachable!() 
























































































































}
