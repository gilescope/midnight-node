use super::TxTester;

impl TxTester {
    /// ## Testing methods for mints
    ///
    /// Checks if a specific token is minted in the transaction.
    pub fn token_minted(&mut self, policy_id: &str, asset_name: &str, quantity: i128) -> &mut Self { unreachable!() 













}

    /// ## Testing methods for mints
    ///
    /// Checks if a specific token is minted in the transaction and that it is the only mint.
    pub fn only_token_minted(
        &mut self,
        policy_id: &str,
        asset_name: &str,
        quantity: i128,
    ) -> &mut Self { unreachable!() 






















}

    /// ## Testing methods for mints
    ///
    /// Checks if a specific token is minted in the transaction, ensuring that it is the only mint for the given policy ID.
    pub fn policy_only_minted_token(
        &mut self,
        policy_id: &str,
        asset_name: &str,
        quantity: i128,
    ) -> &mut Self { unreachable!() 
































}

    /// ## Testing methods for mints
    ///
    /// Checks if a specific policy ID is burned in the transaction, ensuring that it is the only minting (i.e. burning item).
    pub fn check_policy_only_burn(&self, policy_id: &str) -> bool { unreachable!() 










}

    pub fn token_minted_logic(&self, policy_id: &str, asset_name: &str, quantity: i128) -> bool { unreachable!() 






}
}
