use super::maestro::Maestro;
use crate::models::{
    common::BasicResponse,
    transactions::{
        AdditionalUtxo, EvaluateTx, RedeemerEvaluation, TransactionDetails,
        TransactionOutputFromReference, TransactionOutputsFromReferences,
    },
};
use std::{collections::HashMap, error::Error};

impl Maestro {
    pub async fn address_by_output_reference(
        &self,
        tx_hash: &str,
        index: i32,
    ) -> Result<BasicResponse, Box<dyn Error>> { unreachable!() 





}

    pub async fn submit_tx(&self, cbor: &str) -> Result<BasicResponse, Box<dyn Error>> { unreachable!() 




}

    pub async fn transaction_cbor(&self, tx_hash: &str) -> Result<BasicResponse, Box<dyn Error>> { unreachable!() 





}

    pub async fn transaction_details(
        &self,
        tx_hash: &str,
    ) -> Result<TransactionDetails, Box<dyn Error>> { unreachable!() 





}

    pub async fn transaction_output_from_reference(
        &self,
        tx_hash: &str,
        index: i32,
        params: Option<HashMap<String, String>>,
    ) -> Result<TransactionOutputFromReference, Box<dyn Error>> { unreachable!() 
















}

    pub async fn transaction_outputs_from_references(
        &self,
        references: Vec<String>,
        params: Option<HashMap<String, String>>,
    ) -> Result<TransactionOutputsFromReferences, Box<dyn Error>> { unreachable!() 












}

    pub async fn evaluate_tx(
        &self,
        tx_cbor: &str,
        additional_utxos: Vec<AdditionalUtxo>,
    ) -> Result<Vec<RedeemerEvaluation>, Box<dyn Error>> { unreachable!() 









}
}
