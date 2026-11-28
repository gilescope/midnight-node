use pallas_codec::{
    minicbor::{self, bytes::ByteVec, Decode, Encode},
    utils::{OrderPreservingProperties, TagWrap},
};

use pallas_crypto::hash::Hash;

use crate::Error;

pub type Blake2b224 = Hash<28>;

pub type AddressId = Blake2b224;
pub type StakeholderId = Blake2b224;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum AddrDistr {
    SingleKeyDistribution(StakeholderId),
    BootstrapEraDistribution,
}

impl<'b, C> minicbor::Decode<'b, C> for AddrDistr {
    fn decode(d: &mut minicbor::Decoder<'b>, ctx: &mut C) -> Result<Self, minicbor::decode::Error> { unreachable!() 










}
}

impl minicbor::Encode<()> for AddrDistr {
    fn encode<W: minicbor::encode::Write>(
        &self,
        e: &mut minicbor::Encoder<W>,
        _ctx: &mut (),
    ) -> Result<(), minicbor::encode::Error<W::Error>> { unreachable!() 















}
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum AddrType {
    PubKey,
    Script,
    Redeem,
    Other(u32),
}

impl<'b, C> minicbor::Decode<'b, C> for AddrType {
    fn decode(
        d: &mut minicbor::Decoder<'b>,
        _ctx: &mut C,
    ) -> Result<Self, minicbor::decode::Error> { unreachable!() 








}
}

impl<C> minicbor::Encode<C> for AddrType {
    fn encode<W: minicbor::encode::Write>(
        &self,
        e: &mut minicbor::Encoder<W>,
        _ctx: &mut C,
    ) -> Result<(), minicbor::encode::Error<W::Error>> { unreachable!() 








}
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum AddrAttrProperty {
    AddrDistr(AddrDistr),
    DerivationPath(ByteVec),
    NetworkTag(ByteVec),
}

impl<'b, C> minicbor::Decode<'b, C> for AddrAttrProperty {
    fn decode(d: &mut minicbor::Decoder<'b>, ctx: &mut C) -> Result<Self, minicbor::decode::Error> { unreachable!() 










}
}

impl<C> minicbor::Encode<C> for AddrAttrProperty {
    fn encode<W: minicbor::encode::Write>(
        &self,
        e: &mut minicbor::Encoder<W>,
        _ctx: &mut C,
    ) -> Result<(), minicbor::encode::Error<W::Error>> { unreachable!() 




















}
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd)]
pub enum SpendingData {
    PubKey(ByteVec),
    Script(ByteVec),
    Redeem(ByteVec),
}

impl<'b, C> minicbor::Decode<'b, C> for SpendingData {
    fn decode(d: &mut minicbor::Decoder<'b>, ctx: &mut C) -> Result<Self, minicbor::decode::Error> { unreachable!() 











}
}

impl<C> minicbor::Encode<C> for SpendingData {
    fn encode<W: minicbor::encode::Write>(
        &self,
        e: &mut minicbor::Encoder<W>,
        _ctx: &mut C,
    ) -> Result<(), minicbor::encode::Error<W::Error>> { unreachable!() 






















}
}

pub type AddrAttrs = OrderPreservingProperties<AddrAttrProperty>;

#[derive(Debug, Encode, Decode, Clone, PartialEq, Eq, PartialOrd)]
pub struct AddressPayload {
    #[n(0)]
    pub root: AddressId,

    #[n(1)]
    pub attributes: AddrAttrs,

    #[n(2)]
    pub addrtype: AddrType,
}

use cryptoxide::hashing::sha3_256;
impl AddressPayload {
    pub fn hash_address_id(
        addrtype: &AddrType,
        spending_data: &SpendingData,
        attributes: &AddrAttrs,
    ) -> Hash<28> { unreachable!() 




}

    pub fn new(addrtype: AddrType, spending_data: SpendingData, attributes: AddrAttrs) -> Self { unreachable!() 





}

    // bootstrap era + no hdpayload address
    pub fn new_redeem(
        pubkey: pallas_crypto::key::ed25519::PublicKey,
        network_tag: Option<Vec<u8>>,
    ) -> Self { unreachable!() 

















}
}

impl From<AddressPayload> for ByronAddress {
    fn from(value: AddressPayload) -> Self { unreachable!() 

}
}

/// New type wrapping a Byron address primitive
#[derive(Debug, Encode, Decode, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByronAddress {
    #[n(0)]
    pub payload: TagWrap<ByteVec, 24>,

    #[n(1)]
    pub crc: u32,
}

const CRC: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);

impl ByronAddress {
    pub fn new(payload: &[u8], crc: u32) -> Self { unreachable!() 




}

    pub fn from_decoded(payload: AddressPayload) -> Self { unreachable!() 



}

    pub fn from_bytes(value: &[u8]) -> Result<Self, Error> { unreachable!() 

}

    // Tries to decode an address from its hex representation
    pub fn from_base58(value: &str) -> Result<Self, Error> { unreachable!() 


}

    /// Gets a numeric id describing the type of the address
    pub fn typeid(&self) -> u8 { unreachable!() 

}

    pub fn to_vec(&self) -> Vec<u8> { unreachable!() 

}

    pub fn to_base58(&self) -> String { unreachable!() 


}

    pub fn to_hex(&self) -> String { unreachable!() 


}

    pub fn decode(&self) -> Result<AddressPayload, Error> { unreachable!() 

}
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_VECTORS: [&str; 3] = [
        "37btjrVyb4KDXBNC4haBVPCrro8AQPHwvCMp3RFhhSVWwfFmZ6wwzSK6JK1hY6wHNmtrpTf1kdbva8TCneM2YsiXT7mrzT21EacHnPpz5YyUdj64na",
        "DdzFFzCqrht7PQiAhzrn6rNNoADJieTWBt8KeK9BZdUsGyX9ooYD9NpMCTGjQoUKcHN47g8JMXhvKogsGpQHtiQ65fZwiypjrC6d3a4Q",
        "Ae2tdPwUPEZLs4HtbuNey7tK4hTKrwNwYtGqp7bDfCy2WdR3P6735W5Yfpe",
    ];

    #[test]
    fn roundtrip_base58() {
        for vector in TEST_VECTORS {
            let addr = ByronAddress::from_base58(vector).unwrap();
            let ours = addr.to_base58();
            assert_eq!(vector, ours);
        }
    }

    #[test]
    fn roundtrip_cbor() {
        for vector in TEST_VECTORS {
            let addr = ByronAddress::from_base58(vector).unwrap();
            let addr = addr.decode().unwrap();
            let addr = ByronAddress::from_decoded(addr);
            let ours = addr.to_base58();
            assert_eq!(vector, ours);
        }
    }

    #[test]
    fn payload_crc_matches() {
        for vector in TEST_VECTORS {
            let addr = ByronAddress::from_base58(vector).unwrap();
            let crc2 = CRC.checksum(addr.payload.as_ref());
            assert_eq!(crc2, addr.crc);
        }
    }
}
