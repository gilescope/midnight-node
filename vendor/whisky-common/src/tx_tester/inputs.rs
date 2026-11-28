use crate::data::Value;

use super::TxTester;

impl TxTester {
    /// ## Filtering methods for testing inputs
    ///
    /// Not apply filter to inputs
    pub fn all_inputs(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Filtering methods for testing inputs
    ///
    /// Filter inputs by address
    pub fn inputs_at(&mut self, address: &str) -> &mut Self { unreachable!() 








}

    /// ## Filtering methods for testing inputs
    ///
    /// Filter inputs by unit
    pub fn inputs_with(&mut self, unit: &str) -> &mut Self { unreachable!() 












}

    /// ## Filtering methods for testing inputs
    ///
    /// Filter inputs by policy ID
    pub fn inputs_with_policy(&mut self, policy_id: &str) -> &mut Self { unreachable!() 












}

    /// ## Filtering methods for testing inputs
    ///
    /// Filter inputs by address and policy ID
    pub fn inputs_at_with_policy(&mut self, address: &str, policy_id: &str) -> &mut Self { unreachable!() 













}

    /// ## Filtering methods for testing inputs
    ///
    /// Filter inputs by address and unit
    pub fn inputs_at_with(&mut self, address: &str, unit: &str) -> &mut Self { unreachable!() 













}

    /// ## Testing methods for inputs
    ///
    /// *Reminder - It must be called after filtering methods for inputs*
    ///
    /// Check if inputs contain the expected value.
    pub fn inputs_value(&mut self, expected_value: Value) -> &mut Self { unreachable!() 

















}

    /// ## Testing methods for inputs
    ///
    /// *Reminder - It must be called after filtering methods for inputs*
    ///
    /// Check if inputs contain a specific inline datum.
    pub fn inputs_inline_datum_exist(&mut self, datum_cbor: &str) -> &mut Self { unreachable!() 





















}
}
