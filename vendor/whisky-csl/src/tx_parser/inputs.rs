use cardano_serialization_lib as csl;
use whisky_common::{TxIn, UtxoInput, WError};

use super::{utxo_converter::utxo_to_tx_in, CSLParser};

impl CSLParser {
    pub fn get_inputs(&self) -> &Vec<TxIn> { unreachable!() 

}

    pub fn extract_all_required_inputs(tx_hex: &str) -> Result<Vec<String>, WError> { unreachable!() 




































}

    pub fn extract_all_required_utxo_input(tx_hex: &str) -> Result<Vec<UtxoInput>, WError> { unreachable!() 
























}

    pub(super) fn extract_inputs(&mut self) -> Result<(), WError> { unreachable!() 






}
}
