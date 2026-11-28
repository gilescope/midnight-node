//! Utilities required for Byron-era transaction validation.

use std::borrow::Cow;

use crate::utils::{
    ByronError::*,
    ByronProtParams, UTxOs,
    ValidationError::{self, *},
    ValidationResult,
};

use pallas_addresses::byron::{
    AddrAttrs, AddrType, AddressId, AddressPayload, ByronAddress, SpendingData,
};
use pallas_codec::{minicbor::Encoder, utils::CborWrap};
use pallas_crypto::{
    hash::Hash,
    key::ed25519::{PublicKey, Signature},
};
use pallas_primitives::byron::{
    Address, MintedTxPayload, PubKey, Signature as ByronSignature, Twit, Tx, TxIn, TxOut,
};
use pallas_traverse::{MultiEraInput, MultiEraOutput, OriginalHash};

pub fn validate_byron_tx(
    mtxp: &MintedTxPayload,
    utxos: &UTxOs,
    prot_pps: &ByronProtParams,
    prot_magic: &u32,
) -> ValidationResult { unreachable!() 









}

fn check_ins_not_empty(tx: &Tx) -> ValidationResult { unreachable!() 




}

fn check_outs_not_empty(tx: &Tx) -> ValidationResult { unreachable!() 




}

fn check_ins_in_utxos(tx: &Tx, utxos: &UTxOs) -> ValidationResult { unreachable!() 






}

fn check_outs_have_lovelace(tx: &Tx) -> ValidationResult { unreachable!() 






}

fn check_fees(tx: &Tx, size: &u64, utxos: &UTxOs, prot_pps: &ByronProtParams) -> ValidationResult { unreachable!() 





























}

fn is_redeem_utxo(input: &TxIn, utxos: &UTxOs) -> bool { unreachable!() 










}

fn check_size(size: &u64, prot_pps: &ByronProtParams) -> ValidationResult { unreachable!() 




}

fn get_tx_size(mtxp: &MintedTxPayload) -> u64 { unreachable!() 

}

pub enum TaggedSignature<'a> {
    PkWitness(&'a ByronSignature),
    RedeemWitness(&'a ByronSignature),
}

fn check_witnesses(mtxp: &MintedTxPayload, utxos: &UTxOs, prot_magic: &u32) -> ValidationResult { unreachable!() 















}

fn tag_witnesses(wits: &[Twit]) -> Result<Vec<(&PubKey, TaggedSignature)>, ValidationError> { unreachable!() 













}

fn find_tx_out<'a>(input: &'a TxIn, utxos: &'a UTxOs) -> Result<&'a TxOut, ValidationError> { unreachable!() 






}

fn find_raw_witness<'a>(
    tx_out: &TxOut,
    witnesses: &'a Vec<(&'a PubKey, TaggedSignature<'a>)>,
) -> Result<(&'a PubKey, &'a TaggedSignature<'a>), ValidationError> { unreachable!() 
















}

fn mk_byron_address(addr: &Address) -> ByronAddress { unreachable!() 

}

fn redeems(
    pub_key: &PubKey,
    sign: &TaggedSignature,
    root: &AddressId,
    attrs: &AddrAttrs,
    addr_type: &AddrType,
) -> bool { unreachable!() 




}

fn convert_to_addr_type(sign: &TaggedSignature) -> AddrType { unreachable!() 




}

fn mk_spending_data(pub_key: &PubKey, addr_type: &AddrType) -> SpendingData { unreachable!() 





}

fn get_verification_key(pk: &PubKey) -> PublicKey { unreachable!() 



}

fn get_data_to_verify(
    sign: &TaggedSignature,
    prot_magic: &u32,
    tx_hash: &Hash<32>,
) -> Result<Vec<u8>, ValidationError> { unreachable!() 

















}

fn get_signature(tagged_signature: &TaggedSignature<'_>) -> Signature { unreachable!() 







}
