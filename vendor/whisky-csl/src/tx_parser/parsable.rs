use whisky_common::{TxBuilderBody, TxParsable, TxTester, UTxO, UtxoInput, WError};

use crate::WhiskyCSL;

use super::CSLParser;

impl TxParsable for WhiskyCSL {
    fn parse(&mut self, tx_hex: &str, resolved_utxos: &[UTxO]) -> Result<(), WError> { unreachable!() 




}

    fn get_required_inputs(&mut self, tx_hex: &str) -> Result<Vec<UtxoInput>, WError> { unreachable!() 



}

    fn get_builder_body(&self) -> TxBuilderBody { unreachable!() 

}

    fn get_builder_body_without_change(&self) -> TxBuilderBody { unreachable!() 







}

    fn to_tester(&self) -> TxTester { unreachable!() 

}
}
