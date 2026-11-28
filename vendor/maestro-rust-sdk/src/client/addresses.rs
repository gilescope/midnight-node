use super::maestro::Maestro;
use crate::{
    models::addresses::{
        AddressTransactionCount, AddressTransactions, DecodedAddress, UtxoReferencesAtAddress,
        UtxosAtAddress,
    },
    utils,
};
use std::error::Error;

impl Maestro {
    pub async fn decode_address(&self, address: &str) -> Result<DecodedAddress, Box<dyn Error>> { unreachable!() 





}

    pub async fn address_transaction_count(
        &self,
        address: &str,
    ) -> Result<AddressTransactionCount, Box<dyn Error>> { unreachable!() 





}

    pub async fn address_transactions(
        &self,
        address: &str,
        params: Option<&utils::Parameters>,
    ) -> Result<AddressTransactions, Box<dyn Error>> { unreachable!() 






}

    pub async fn payment_credential_transactions(
        &self,
        payment_credential: &str,
        params: Option<utils::Parameters>,
    ) -> Result<AddressTransactions, Box<dyn Error>> { unreachable!() 









}

    pub async fn utxo_references_at_address(
        &self,
        address: &str,
        params: Option<utils::Parameters>,
    ) -> Result<UtxoReferencesAtAddress, Box<dyn Error>> { unreachable!() 






}

    pub async fn utxos_at_address(
        &self,
        address: &str,
        params: Option<utils::Parameters>,
    ) -> Result<UtxosAtAddress, Box<dyn Error>> { unreachable!() 





}

    pub async fn utxos_at_addresses(
        &self,
        addresses: Vec<String>,
        params: Option<utils::Parameters>,
    ) -> Result<UtxosAtAddress, Box<dyn Error>> { unreachable!() 





}

    pub async fn utxos_by_payment_credential(
        &self,
        payment_credential: &str,
        params: Option<utils::Parameters>,
    ) -> Result<UtxosAtAddress, Box<dyn Error>> { unreachable!() 








}
}
