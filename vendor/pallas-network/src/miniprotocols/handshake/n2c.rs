use std::collections::HashMap;

use pallas_codec::minicbor::data::Type;
use pallas_codec::minicbor::{decode, encode, Decode, Decoder, Encode, Encoder};

use super::protocol::NetworkMagic;

pub type VersionTable = super::protocol::VersionTable<VersionData>;

const PROTOCOL_V1: u64 = 1;
const PROTOCOL_V2: u64 = 32770;
const PROTOCOL_V3: u64 = 32771;
const PROTOCOL_V4: u64 = 32772;
const PROTOCOL_V5: u64 = 32773;
const PROTOCOL_V6: u64 = 32774;
const PROTOCOL_V7: u64 = 32775;
const PROTOCOL_V8: u64 = 32776;
const PROTOCOL_V9: u64 = 32777;
const PROTOCOL_V10: u64 = 32778;
const PROTOCOL_V11: u64 = 32779;
const PROTOCOL_V12: u64 = 32780;
const PROTOCOL_V13: u64 = 32781;
const PROTOCOL_V14: u64 = 32782;
const PROTOCOL_V15: u64 = 32783;
const PROTOCOL_V16: u64 = 32784;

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
