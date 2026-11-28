use crate::builder::TxBuilder;
use crate::*;

pub mod inputs;
pub mod mints;
pub mod withdrawal;

#[derive(Debug, Clone)]
pub enum WhiskyScriptType {
    Spending,
    Minting,
    Withdrawal,
}

pub struct WhiskyTx {
    pub tx_builder: TxBuilder,
    pub current_script_type: Option<WhiskyScriptType>,
}

#[derive(Debug, Clone)]
pub struct RefScriptInput {
    pub tx_hash: String,
    pub tx_index: u32,
    pub script_hash: String,
    pub script_size: usize,
}

impl WhiskyTx {
    pub fn new() -> Self { unreachable!() 




}

    pub fn provide_script(&mut self, script_cbor: &str) -> Result<&mut Self, WError> { unreachable!() 










}

    pub fn inline_script(
        &mut self,
        tx_hash: &str,
        tx_index: u32,
        script_hash: &str,
        script_size: usize,
    ) -> Result<&mut Self, WError> { unreachable!() 






















}

    pub async fn build(&mut self) -> Result<String, WError> { unreachable!() 


}
}

impl Default for WhiskyTx {
    fn default() -> Self { unreachable!() 

}
}
