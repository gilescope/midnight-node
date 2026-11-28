use super::{TxBuilder, WData, WRedeemer};

use crate::*;

impl TxBuilder {
    /// ## Transaction building method
    ///
    /// Indicate that the transaction is spending a Plutus script in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `language_version` - The language version of the script
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn spending_plutus_script(&mut self, language_version: &LanguageVersion) -> &mut Self { unreachable!() 





}

    /// ## Transaction building method
    ///
    /// Indicate that the transaction is spending a Plutus script v1 in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn spending_plutus_script_v1(&mut self) -> &mut Self { unreachable!() 


}
    /// ## Transaction building method
    ///
    /// Indicate that the transaction is spending a Plutus script v2 in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn spending_plutus_script_v2(&mut self) -> &mut Self { unreachable!() 


}
    /// ## Transaction building method
    ///
    /// Indicate that the transaction is spending a Plutus script v3 in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn spending_plutus_script_v3(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Transaction building method
    ///
    /// Add a transaction input to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `tx_hash` - The transaction hash
    /// * `tx_index` - The transaction index
    /// * `amount` - The amount of assets
    /// * `address` - The address
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn tx_in(
        &mut self,
        tx_hash: &str,
        tx_index: u32,
        amount: &[Asset],
        address: &str,
    ) -> &mut Self {
        if self.tx_in_item.is_some() {
            self.queue_input();
        }
        match self.adding_script_input {
            Some(_) => {
                let item = TxIn::ScriptTxIn(ScriptTxIn {
                    tx_in: TxInParameter {
                        tx_hash: tx_hash.to_string(),
                        tx_index,
                        amount: Some(amount.to_vec()),
                        address: Some(address.to_string()),
                    },
                    script_tx_in: ScriptTxInParameter {
                        script_source: None,
                        datum_source: None,
                        redeemer: None,
                    },
                });
                self.tx_in_item = Some(item);
            }
            None => {
                let item = TxIn::PubKeyTxIn(PubKeyTxIn {
                    tx_in: TxInParameter {
                        tx_hash: tx_hash.to_string(),
                        tx_index,
                        amount: Some(amount.to_vec()),
                        address: Some(address.to_string()),
                    },
                });
                self.tx_in_item = Some(item);
            }
        }
        self
    }

    /// ## Transaction building method
    ///
    /// Add a transaction input script to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `script_cbor` - The script in CBOR format
    /// * `version` - The language version, leave as None for Native scripts
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn tx_in_script(&mut self, script_cbor: &str) -> &mut Self { unreachable!() 








































}

    /// ## Transaction building method
    ///
    /// Set the transaction input datum value in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `data` - The datum value
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn tx_in_datum_value(&mut self, data: &WData) -> &mut Self { unreachable!() 
























}

    /// ## Transaction building method
    ///
    /// Indicate that the transaction input has an inline datum in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn tx_in_inline_datum_present(&mut self) -> &mut Self { unreachable!() 




















}

    /// ## Transaction building method
    ///
    /// Set the transaction input redeemer value in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `redeemer` - The redeemer value
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn tx_in_redeemer_value(&mut self, redeemer: &WRedeemer) -> &mut Self { unreachable!() 
























}

    /// ## Transaction building method
    ///
    /// Add a spending transaction input reference to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `tx_hash` - The transaction hash
    /// * `tx_index` - The transaction index
    /// * `script_hash` - The spending script hash
    /// * `script_size` - Size of the script
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn spending_tx_in_reference(
        &mut self,
        tx_hash: &str,
        tx_index: u32,
        script_hash: &str,
        script_size: usize,
    ) -> &mut Self { unreachable!() 






























}

    /// ## Transaction building method
    ///
    /// Indicate that the spending reference transaction input has an inline datum in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn spending_reference_tx_in_inline_datum_present(&mut self) -> &mut Self { unreachable!() 

}

    /// ## Transaction building method
    ///
    /// Set the spending reference transaction input redeemer value in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `redeemer` - The redeemer value
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn spending_reference_tx_in_redeemer_value(&mut self, redeemer: &WRedeemer) -> &mut Self { unreachable!() 

}

    /// ## Transaction building method
    ///
    /// Add a read-only transaction input reference to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `tx_hash` - The transaction hash
    /// * `tx_index` - The transaction index
    /// * `script_size` - The size of the script contained at the reference input (None if it doesn't contain a script)
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn read_only_tx_in_reference(
        &mut self,
        tx_hash: &str,
        tx_index: u32,
        script_size: Option<usize>,
    ) -> &mut Self { unreachable!() 






}

    /// ## Transaction building method
    ///
    /// Add a transaction input collateral to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `tx_hash` - The transaction hash
    /// * `tx_index` - The transaction index
    /// * `amount` - The amount of assets
    /// * `address` - The address
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn tx_in_collateral(
        &mut self,
        tx_hash: &str,
        tx_index: u32,
        amount: &[Asset],
        address: &str,
    ) -> &mut Self {
        let collateral_item = self.collateral_item.take();
        if let Some(collateral_item) = collateral_item {
            self.tx_builder_body.collaterals.push(collateral_item);
        }
        self.collateral_item = Some(PubKeyTxIn {
            tx_in: TxInParameter {
                tx_hash: tx_hash.to_string(),
                tx_index,
                amount: Some(amount.to_vec()),
                address: Some(address.to_string()),
            },
        });
        self
    }
}
