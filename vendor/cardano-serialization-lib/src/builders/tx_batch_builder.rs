use crate::*;
use batch_tools::asset_categorizer::AssetCategorizer;
use batch_tools::proposals::TxProposal;

#[wasm_bindgen]
pub struct TransactionBatchList(Vec<TransactionBatch>);

#[wasm_bindgen]
impl TransactionBatchList {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn get(&self, index: usize) -> TransactionBatch {
        self.0[index].clone()
    }
}

impl<'a> IntoIterator for &'a TransactionBatchList {
    type Item = &'a TransactionBatch;
    type IntoIter = std::slice::Iter<'a, TransactionBatch>;

    fn into_iter(self) -> std::slice::Iter<'a, TransactionBatch> { unreachable!() 

}
}

#[wasm_bindgen]
#[derive(Clone)]
pub struct TransactionBatch {
    transactions: Vec<Transaction>,
}

#[wasm_bindgen]
impl TransactionBatch {
    pub fn len(&self) -> usize {
        self.transactions.len()
    }

    pub fn get(&self, index: usize) -> Transaction {
        self.transactions[index].clone()
    }
}

impl<'a> IntoIterator for &'a TransactionBatch {
    type Item = &'a Transaction;
    type IntoIter = std::slice::Iter<'a, Transaction>;

    fn into_iter(self) -> std::slice::Iter<'a, Transaction> { unreachable!() 

}
}

impl TransactionBatch {
    pub fn new() -> Self { unreachable!() 



}

    pub fn add_transaction(&mut self, transaction: Transaction) { unreachable!() 

}
}

struct TxBatchBuilder {
    asset_groups: AssetCategorizer,
    tx_proposals: Vec<TxProposal>,
}

impl TxBatchBuilder {
    pub fn new(
        utxos: &TransactionUnspentOutputs,
        address: &Address,
        config: &TransactionBuilderConfig,
    ) -> Result<Self, JsError> { unreachable!() 





}

    pub fn build(
        &mut self,
        utxos: &TransactionUnspentOutputs,
    ) -> Result<TransactionBatch, JsError> { unreachable!() 



























}
}

#[wasm_bindgen]
pub fn create_send_all(
    address: &Address,
    utxos: &TransactionUnspentOutputs,
    config: &TransactionBuilderConfig,
) -> Result<TransactionBatchList, JsError> {
    let mut tx_batch_builder = TxBatchBuilder::new(utxos, address, config)?;
    let batch = tx_batch_builder.build(utxos)?;
    Ok(TransactionBatchList(vec![batch]))
}
