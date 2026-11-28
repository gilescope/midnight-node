use crate::*;

use super::{TxBuilder, WRedeemer};

impl TxBuilder {
    /// ## Transaction building method
    ///
    /// Indicate that the transaction is withdrawing using a plutus staking script in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `language_version` - The language version of the script
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal_plutus_script(&mut self, language_version: &LanguageVersion) -> &mut Self { unreachable!() 





}

    /// ## Transaction building method
    ///
    /// Indicate that the transaction is withdrawing using a plutus V1 staking script in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal_plutus_script_v1(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Transaction building method
    ///
    /// Indicate that the transaction is withdrawing using a plutus V2 staking script in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal_plutus_script_v2(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Transaction building method
    ///
    /// Indicate that the transaction is withdrawing using a plutus V3 staking script in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal_plutus_script_v3(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Transaction building method
    ///
    /// Add a withdrawal reference to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `tx_hash` - The transaction hash
    /// * `tx_index` - The transaction index
    /// * `withdrawal_script_hash` - The withdrawal script hash
    /// * `script_size` - Size of the script
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal_tx_in_reference(
        &mut self,
        tx_hash: &str,
        tx_index: u32,
        withdrawal_script_hash: &str,
        script_size: usize,
    ) -> &mut Self { unreachable!() 











































}

    /// ## Transaction building method
    ///
    /// Withdraw stake rewards in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `stake_address` - The address corresponding to the stake key
    /// * `coin` - The amount of lovelaces in the withdrawal
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal(&mut self, stake_address: &str, coin: u64) -> &mut Self { unreachable!() 























}

    /// ## Transaction building method
    ///
    /// Add a withdrawal script to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `script_cbor` - The script in CBOR format
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal_script(&mut self, script_cbor: &str) -> &mut Self { unreachable!() 































}

    /// ## Transaction building method
    ///
    /// Set the transaction withdrawal redeemer value in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `redeemer` - The redeemer value
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal_redeemer_value(&mut self, redeemer: &WRedeemer) -> &mut Self { unreachable!() 
























}

    /// ## Transaction building method
    ///
    /// Set the withdrawal reference redeemer value in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `redeemer` - The redeemer value
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn withdrawal_reference_tx_in_redeemer_value(&mut self, redeemer: &WRedeemer) -> &mut Self { unreachable!() 

}
}
