use crate::*;

use super::{TxBuilder, Vote, WRedeemer};

impl TxBuilder {
    /// ## Transaction building method
    ///
    /// Indicate that the transaction is voting using a plutus staking script in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `language_version` - The language version of the script
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn voting_plutus_script(&mut self, language_version: &LanguageVersion) -> &mut Self { unreachable!() 





}

    /// ## Transaction building method
    ///
    /// Indicate that the transaction is voting using a plutus V1 staking script in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn voting_plutus_script_v1(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Transaction building method
    ///
    /// Indicate that the transaction is voting using a plutus V2 staking script in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn voting_plutus_script_v2(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Transaction building method
    ///
    /// Indicate that the transaction is voting using a plutus V3 staking script in the TxBuilder instance
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn voting_plutus_script_v3(&mut self) -> &mut Self { unreachable!() 


}

    /// ## Transaction building method
    ///
    /// Add a vote reference to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `tx_hash` - The transaction hash
    /// * `tx_index` - The transaction index
    /// * `vote_script_hash` - The vote script hash
    /// * `version` - The language version, if the language version is None, the script is assumed to be a Native Script
    /// * `script_size` - Size of the script
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn vote_tx_in_reference(
        &mut self,
        tx_hash: &str,
        tx_index: u32,
        vote_script_hash: &str,
        script_size: usize,
    ) -> &mut Self { unreachable!() 











































}

    /// ## Transaction building method
    ///
    /// Add a vote in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `voter` - The voter, can be a ConstitutionalCommittee, a DRep or a StakePool
    /// * `gov_action_id` - The transaction hash and transaction id of the governance action
    /// * `voting_precedure` - The voting kind (yes, no, abstain) with an optional anchor
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn vote(
        &mut self,
        voter: &Voter,
        gov_action_id: &RefTxIn,
        voting_procedure: &VotingProcedure,
    ) -> &mut Self { unreachable!() 



























}

    /// ## Transaction building method
    ///
    /// Add a vote script to the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `script_cbor` - The script in CBOR format
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn vote_script(&mut self, script_cbor: &str) -> &mut Self { unreachable!() 































}

    /// ## Transaction building method
    ///
    /// Set the transaction vote redeemer value in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `redeemer` - The redeemer value
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn vote_redeemer_value(&mut self, redeemer: &WRedeemer) -> &mut Self { unreachable!() 
























}

    /// ## Transaction building method
    ///
    /// Set the vote reference redeemer value in the TxBuilder instance
    ///
    /// ### Arguments
    ///
    /// * `redeemer` - The redeemer value
    ///
    /// ### Returns
    ///
    /// * `Self` - The TxBuilder instance
    pub fn vote_reference_tx_in_redeemer_value(&mut self, redeemer: &WRedeemer) -> &mut Self { unreachable!() 

}
}
