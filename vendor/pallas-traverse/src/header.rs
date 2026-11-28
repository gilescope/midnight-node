use std::borrow::Cow;
use std::ops::Deref;

use pallas_codec::minicbor;
use pallas_crypto::hash::Hash;
use pallas_primitives::{alonzo, babbage, byron};

use crate::{wellknown::GenesisValues, Era, Error, MultiEraHeader, OriginalHash};

impl<'b> MultiEraHeader<'b> {
    pub fn decode(tag: u8, subtag: Option<u8>, cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




















}

    pub fn cbor(&self) -> &'b [u8] { unreachable!() 






}

    pub fn number(&self) -> u64 { unreachable!() 











}

    pub fn slot(&self) -> u64 { unreachable!() 












}

    pub fn hash(&self) -> Hash<32> { unreachable!() 






}

    pub fn previous_hash(&self) -> Option<Hash<32>> { unreachable!() 






}

    pub fn header_body_cbor(&self) -> Option<&'b [u8]> { unreachable!() 






}

    pub fn vrf_vkey(&self) -> Option<&[u8]> { unreachable!() 






}

    pub fn issuer_vkey(&self) -> Option<&[u8]> { unreachable!() 






}

    pub fn leader_vrf_output(&self) -> Result<Vec<u8>, Error> { unreachable!() 






}

    pub fn nonce_vrf_output(&self) -> Result<Vec<u8>, Error> { unreachable!() 






}

    pub fn as_eb(&self) -> Option<&byron::EbbHead> { unreachable!() 




}

    pub fn as_byron(&self) -> Option<&byron::BlockHead> { unreachable!() 




}

    pub fn as_alonzo(&self) -> Option<&alonzo::MintedHeader> { unreachable!() 




}

    pub fn as_babbage(&self) -> Option<&babbage::MintedHeader> { unreachable!() 




}
}
