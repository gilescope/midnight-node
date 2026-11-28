//! Utilities required for Byron-era transaction validation.

use std::borrow::Cow;

use crate::utils::{
    
ByronProtParams, UTxOs,
    ValidationError::{self},
    ValidationResult,
};

use pallas_addresses::byron::{
    AddrAttrs, AddrType, AddressId, ByronAddress, SpendingData,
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

























































































pub enum TaggedSignature<'a> {
    PkWitness(&'a ByronSignature),
    RedeemWitness(&'a ByronSignature),
}









































































































































