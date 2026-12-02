use digest::{
    Digest,
    block_api::{Block, BlockSizeUser},
};

pub(crate) const IPAD: u8 = 0x36;
pub(crate) const OPAD: u8 = 0x5C;

pub(crate) fn get_der_key<D: Digest + BlockSizeUser>(key: &[u8]) -> Block<D> { unreachable!() 






















}
