use super::context::ParserContext;
use super::context::RedeemerIndex;
use super::context::Script;
use super::CSLParser;
use cardano_serialization_lib as csl;
use whisky_common::{
    PlutusScriptWithdrawal, PubKeyWithdrawal, ScriptSource, SimpleScriptSource,
    SimpleScriptWithdrawal, WError, Withdrawal,
};

impl CSLParser {
    pub fn get_withdrawals(&self) -> &Vec<Withdrawal> { unreachable!() 

}

    pub(super) fn extract_withdrawals(&mut self) -> Result<(), WError> { unreachable!() 





}
}

pub fn csl_withdrawals_to_withdrawals(
    withdrawals: &csl::Withdrawals,
    context: &ParserContext,
) -> Result<Vec<Withdrawal>, WError> { unreachable!() 


















































































}
