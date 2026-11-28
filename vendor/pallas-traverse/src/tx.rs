use std::{borrow::Cow, collections::HashSet, ops::Deref};

use itertools::Itertools;
use pallas_codec::{minicbor, utils::KeepRaw};
use pallas_crypto::hash::Hash;
use pallas_primitives::{
    alonzo,
    babbage::{self, NetworkId},
    byron, conway,
};

use crate::{
    Era, Error, MultiEraCert, MultiEraInput, MultiEraMeta, MultiEraOutput, MultiEraPolicyAssets,
    MultiEraSigners, MultiEraTx, MultiEraUpdate, MultiEraWithdrawals, OriginalHash,
};

impl<'b> MultiEraTx<'b> {
    pub fn from_byron(tx: &'b byron::MintedTxPayload<'b>) -> Self { unreachable!() 

}

    pub fn from_alonzo_compatible(tx: &'b alonzo::MintedTx<'b>, era: Era) -> Self { unreachable!() 

}

    pub fn from_babbage(tx: &'b babbage::MintedTx<'b>) -> Self { unreachable!() 

}

    pub fn encode(&self) -> Vec<u8> { unreachable!() 







}

    pub fn decode_for_era(era: Era, cbor: &'b [u8]) -> Result<Self, minicbor::decode::Error> {
        match era {
            Era::Byron => {
                let tx = minicbor::decode(cbor)?;
                let tx = Box::new(Cow::Owned(tx));
                Ok(MultiEraTx::Byron(tx))
            }
            Era::Shelley | Era::Allegra | Era::Mary | Era::Alonzo => {
                let tx = minicbor::decode(cbor)?;
                let tx = Box::new(Cow::Owned(tx));
                Ok(MultiEraTx::AlonzoCompatible(tx, era))
            }
            Era::Babbage => {
                let tx = minicbor::decode(cbor)?;
                let tx = Box::new(Cow::Owned(tx));
                Ok(MultiEraTx::Babbage(tx))
            }
            Era::Conway => {
                let tx = minicbor::decode(cbor)?;
                let tx = Box::new(Cow::Owned(tx));
                Ok(MultiEraTx::Conway(tx))
            }
        }
    }

    /// Try decode a transaction via every era's encoding format, starting with
    /// the most recent and returning on first success, or None if none are
    /// successful
    ///
    /// NOTE: Until Conway is officially released, this method favors Babbage
    /// decoding over Conway decoding. This means that we'll attempt to
    /// decode using Babbage first even if Conway is newer.
    pub fn decode(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 





















}

    pub fn era(&self) -> Era { unreachable!() 






}

    pub fn hash(&self) -> Hash<32> { unreachable!() 






}

    pub fn outputs(&self) -> Vec<MultiEraOutput> { unreachable!() 


























}

    pub fn output_at(&self, index: usize) -> Option<MultiEraOutput> { unreachable!() 






















}

    /// Return the transaction inputs
    ///
    /// NOTE: It is possible for this to return duplicates before some point in the chain history. See https://github.com/input-output-hk/cardano-ledger/commit/a342b74f5db3d3a75eae3e2abe358a169701b1e7
    pub fn inputs(&self) -> Vec<MultiEraInput> { unreachable!() 


























}

    /// Return inputs as expected for processing
    ///
    /// To process inputs we need a set (no duplicates) and lexicographical
    /// order (hash#idx). This function will take the raw inputs and apply a
    /// sort following these requirements.
    pub fn inputs_sorted_set(&self) -> Vec<MultiEraInput> { unreachable!() 





}

    pub fn mints_sorted_set(&self) -> Vec<MultiEraPolicyAssets> { unreachable!() 





}

    pub fn withdrawals_sorted_set(&self) -> Vec<(&[u8], u64)> { unreachable!() 















}

    /// Return the transaction reference inputs
    ///
    /// NOTE: It is possible for this to return duplicates. See
    /// https://github.com/input-output-hk/cardano-ledger/commit/a342b74f5db3d3a75eae3e2abe358a169701b1e7
    pub fn reference_inputs(&self) -> Vec<MultiEraInput> { unreachable!() 

















}

    pub fn certs(&self) -> Vec<MultiEraCert> { unreachable!() 
























}

    pub fn update(&self) -> Option<MultiEraUpdate> { unreachable!() 














}

    pub fn mints(&self) -> Vec<MultiEraPolicyAssets> { unreachable!() 
























}

    /// Return the transaction collateral inputs
    ///
    /// NOTE: It is possible for this to return duplicates. See
    /// https://github.com/input-output-hk/cardano-ledger/commit/a342b74f5db3d3a75eae3e2abe358a169701b1e7
    pub fn collateral(&self) -> Vec<MultiEraInput> { unreachable!() 
























}

    pub fn collateral_return(&self) -> Option<MultiEraOutput> { unreachable!() 













}

    pub fn total_collateral(&self) -> Option<u64> { unreachable!() 





}

    /// Returns the list of inputs consumed by the Tx
    ///
    /// Helper method to abstract the logic of which inputs are consumed
    /// depending on the validity of the Tx. If the Tx is valid, this method
    /// will return the list of inputs. If the tx is invalid, it will return the
    /// collateral.
    pub fn consumes(&self) -> Vec<MultiEraInput> { unreachable!() 











}

    /// Returns a list of tuples of the outputs produced by the Tx with their
    /// indexes
    ///
    /// Helper method to abstract the logic of which outputs are produced
    /// depending on the validity of the Tx. If the Tx is valid, this method
    /// will return the list of outputs. If the Tx is invalid it will return the
    /// collateral return if one is present or an empty list if not. Note that
    /// the collateral return output index is defined as the next available
    /// index after the txouts (Babbage spec, ch 4).
    pub fn produces(&self) -> Vec<(usize, MultiEraOutput)> { unreachable!() 








}

    /// Returns the *produced* output at the given index if one exists
    ///
    /// If the transaction is valid the outputs are produced, otherwise the
    /// collateral return output is produced at index |outputs.len()| if one is
    /// present. This function gets the *produced* output for an index if one
    /// exists. It behaves exactly as `outputs_at` for valid transactions, but
    /// for invalid transactions it returns None except for if the index points
    /// to the collateral-return output and one is present in the transaction,
    /// in which case it returns the collateral-return output.
    pub fn produces_at(&self, index: usize) -> Option<MultiEraOutput> { unreachable!() 










}

    /// Returns the list of UTxO required by the Tx
    ///
    /// Helper method to yield all of the UTxO that the Tx requires in order to
    /// be fulfilled. This includes normal inputs, reference inputs and
    /// collateral.
    pub fn requires(&self) -> Vec<MultiEraInput> { unreachable!() 

}

    pub fn withdrawals(&self) -> MultiEraWithdrawals { unreachable!() 















}

    pub fn fee(&self) -> Option<u64> { unreachable!() 






}

    pub fn ttl(&self) -> Option<u64> { unreachable!() 






}

    /// Returns the fee or attempts to compute it
    ///
    /// If the fee is available as part of the tx data (post-byron), this
    /// function will return the existing value. For byron txs, this method
    /// attempts to compute the value by using the linear fee policy.
    #[cfg(feature = "unstable")]
    pub fn fee_or_compute(&self) -> u64 { unreachable!() 






}

    pub(crate) fn aux_data(&self) -> Option<&KeepRaw<'_, alonzo::AuxiliaryData>> { unreachable!() 


















}

    pub fn metadata(&self) -> MultiEraMeta { unreachable!() 














}

    pub fn required_signers(&self) -> MultiEraSigners { unreachable!() 





















}

    pub fn validity_start(&self) -> Option<u64> { unreachable!() 






}

    pub fn network_id(&self) -> Option<NetworkId> { unreachable!() 






}

    pub fn is_valid(&self) -> bool { unreachable!() 






}

    pub fn as_babbage(&self) -> Option<&babbage::MintedTx> { unreachable!() 




}

    pub fn as_alonzo(&self) -> Option<&alonzo::MintedTx> { unreachable!() 




}

    pub fn as_byron(&self) -> Option<&byron::MintedTxPayload> { unreachable!() 




}

    pub fn as_conway(&self) -> Option<&conway::MintedTx> { unreachable!() 




}
}
