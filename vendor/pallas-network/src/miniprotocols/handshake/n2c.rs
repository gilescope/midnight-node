use std::collections::HashMap;

use pallas_codec::minicbor::data::Type;
use pallas_codec::minicbor::{decode, encode, Decode, Decoder, Encode, Encoder};

use super::protocol::NetworkMagic;

pub type VersionTable = super::protocol::VersionTable<VersionData>;


















impl VersionTable {
    pub fn v1_and_above(network_magic: u64) -> VersionTable { unreachable!() 






















}

    pub fn only_v10(network_magic: u64) -> VersionTable { unreachable!() 





}

    pub fn v10_and_above(network_magic: u64) -> VersionTable { unreachable!() 













}

    pub fn v15_with_query(network_magic: u64) -> VersionTable { unreachable!() 





}
}

#[derive(Debug, Clone, PartialEq)]
pub struct VersionData(NetworkMagic, Option<bool>);

impl VersionData {
    pub fn new(magic: NetworkMagic, param: Option<bool>) -> Self { unreachable!() 

}
}

impl Encode<()> for VersionData {
    fn encode<W: encode::Write>(
        &self,
        e: &mut Encoder<W>,
        _ctx: &mut (),
    ) -> Result<(), encode::Error<W::Error>> { unreachable!() 












}
}

impl<'b> Decode<'b, ()> for VersionData {
    fn decode(d: &mut Decoder<'b>, _ctx: &mut ()) -> Result<Self, decode::Error> { unreachable!() 













}
}
