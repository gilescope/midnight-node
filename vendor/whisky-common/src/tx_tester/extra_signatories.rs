use super::TxTester;

impl TxTester {
    /// ## Testing methods for required signers
    ///
    /// Checks if a specific key is signed in the transaction.
    pub fn key_signed(&mut self, key_hash: &str) -> &mut Self { unreachable!() 








}

    /// ## Testing methods for required signers
    ///
    /// Checks if any one of the specified keys is signed in the transaction.
    pub fn one_of_keys_signed(&mut self, key_hashes: &[String]) -> &mut Self { unreachable!() 














}

    /// ## Testing methods for required signers
    ///
    /// Checks if all specified keys are signed in the transaction.
    pub fn all_keys_signed(&mut self, key_hashes: &[String]) -> &mut Self { unreachable!() 



















}

    fn key_signed_logic(&mut self, key_hash: &str) -> bool { unreachable!() 




}
}
