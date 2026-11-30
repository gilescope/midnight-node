use anyhow::{anyhow, Result};
use pallas_codec::minicbor as minicbor;

#[derive(Debug, Clone, Copy)]
pub enum OutputEncoding {
    SingleCBOR,
    DoubleCBOR,
    PurePlutusScriptBytes,
}

static SUPPORTED_PLUTUS_VERSIONS: &[[u8; 3]] = &[
    [1, 0, 0], // Plutus V1
    [1, 1, 0], // Plutus V3
];

pub fn normalize_plutus_script(
    plutus_script: &[u8],
    encoding: OutputEncoding,
) -> Result<Vec<u8>> { unreachable!() 


}

fn get_pure_plutus_bytes(plutus_script: &[u8]) -> Result<Vec<u8>> { unreachable!() 




















}

fn has_supported_plutus_version(plutus_script: &[u8]) -> bool { unreachable!() 







}

fn try_decode_cbor_bytes(input: &[u8]) -> Result<Vec<u8>> { unreachable!() 



}

#[derive(Debug)]
struct ByteWrapper(Vec<u8>);


impl<'b, C> minicbor::Decode<'b, C> for ByteWrapper
{
    fn decode(d: &mut minicbor::Decoder<'b>, _ctx: &mut C) -> std::result::Result<Self, minicbor::decode::Error> { unreachable!() 


}
}

impl<C> minicbor::Encode<C> for ByteWrapper
{
    fn encode<W: minicbor::encode::Write>(
        &self,
        e: &mut minicbor::Encoder<W>,
        _ctx: &mut C,
    ) -> std::result::Result<(), minicbor::encode::Error<W::Error>> { unreachable!() 


}
}

fn apply_encoding(pure_plutus_script: &[u8], output_encoding: OutputEncoding) -> Result<Vec<u8>> { unreachable!() 








}

fn apply_cbor_encoding(bytes: &[u8]) -> Result<Vec<u8>> { unreachable!() 



}