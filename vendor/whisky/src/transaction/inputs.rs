use crate::*;

use crate::builder::{WData, WRedeemer};

use super::WhiskyTx;

pub struct TxInput {
    pub utxo: UTxO,
    pub datum: InputDatum,
}

pub enum InputDatum {
    Hash(WData),
    Inline,
}

impl WhiskyTx {
    pub fn unlock_with_full_eval(
        &mut self,
        language_version: &LanguageVersion,
        input: &[TxInput],
        redeemer: &WRedeemer,
        script_cbor: &str,
        ref_script_input: Option<UTxO>,
    ) -> Result<&mut Self, WError> { unreachable!() 





































}

    pub fn add_collateral(&mut self, collateral: &UTxO) -> Result<&mut Self, WError> { unreachable!() 







}
}
