use crate::{data::Value, Datum};

use super::TxTester;

impl TxTester {
    /// ## Filtering methods for testing outputs
    ///
    /// Not apply filter to outputs
    pub fn all_outputs(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Filtering methods for testing outputs
    ///
    /// Filter outputs by address
    pub fn outputs_at(&mut self, address: &str) -> &mut Self { unreachable!() 








}

    /// ## Filtering methods for testing outputs
    ///
    /// Filter outputs by unit
    pub fn outputs_with(&mut self, unit: &str) -> &mut Self { unreachable!() 












}

    /// ## Filtering methods for testing outputs
    ///
    /// Filter outputs by policy ID
    pub fn outputs_with_policy(&mut self, policy_id: &str) -> &mut Self { unreachable!() 












}

    /// ## Filtering methods for testing outputs
    ///
    /// Filter outputs by address and policy ID
    pub fn outputs_at_with_policy(&mut self, address: &str, policy_id: &str) -> &mut Self { unreachable!() 












}

    /// ## Filtering methods for testing outputs
    ///
    /// Filter outputs by address and unit
    pub fn outputs_at_with(&mut self, address: &str, unit: &str) -> &mut Self { unreachable!() 












}

    /// ## Testing methods for outputs
    ///
    /// *Reminder - It must be called after filtering methods for outputs*
    ///
    /// Check if outputs contain the expected value.
    pub fn outputs_value(&mut self, expected_value: Value) -> &mut Self { unreachable!() 















}

    /// ## Testing methods for outputs
    ///
    /// *Reminder - It must be called after filtering methods for outputs*
    ///
    /// Check if outputs contain a specific inline datum.
    pub fn outputs_inline_datum_exist(&mut self, datum_cbor: &str) -> &mut Self { unreachable!() 




















}
}
