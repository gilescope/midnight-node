use std::{borrow::Cow, ops::Deref};

use pallas_codec::minicbor;
use pallas_crypto::hash::Hash;
use pallas_primitives::{alonzo, babbage, byron, conway};

use crate::{
    probe, support, Era, Error, MultiEraBlock, MultiEraHeader, MultiEraTx, MultiEraUpdate,
};

type BlockWrapper<T> = (u16, T);

impl<'b> MultiEraBlock<'b> {
    pub fn decode_epoch_boundary(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




}

    pub fn decode_byron(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




}

    pub fn decode_shelley(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




}

    pub fn decode_allegra(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




}

    pub fn decode_mary(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




}

    pub fn decode_alonzo(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




}

    pub fn decode_babbage(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




}

    pub fn decode_conway(cbor: &'b [u8]) -> Result<Self, Error> { unreachable!() 




}

    pub fn decode(cbor: &'b [u8]) -> Result<MultiEraBlock<'b>, Error> { unreachable!() 













}

    pub fn header(&self) -> MultiEraHeader<'_> { unreachable!() 













}

    /// Returns the block number (aka: height)
    pub fn number(&self) -> u64 { unreachable!() 

}

    pub fn era(&self) -> Era { unreachable!() 







}

    pub fn hash(&self) -> Hash<32> { unreachable!() 

}

    pub fn slot(&self) -> u64 { unreachable!() 

}

    /// Builds a vec with the Txs of the block
    pub fn txs(&self) -> Vec<MultiEraTx> { unreachable!() 



















}

    /// Returns true if the there're no tx in the block
    pub fn is_empty(&self) -> bool { unreachable!() 







}

    /// Returns the count of txs in the block
    pub fn tx_count(&self) -> usize { unreachable!() 







}

    /// Returns true if the block has any auxiliary data
    pub fn has_aux_data(&self) -> bool { unreachable!() 







}

    /// Returns any block-level param update proposals (byron-specific)
    pub fn update(&self) -> Option<MultiEraUpdate> { unreachable!() 














}

    pub fn as_alonzo(&self) -> Option<&alonzo::MintedBlock> { unreachable!() 




}

    pub fn as_babbage(&self) -> Option<&babbage::MintedBlock> { unreachable!() 




}

    pub fn as_byron(&self) -> Option<&byron::MintedBlock> { unreachable!() 




}

    pub fn as_conway(&self) -> Option<&conway::MintedBlock> { unreachable!() 




}

    /// Return the size of the serialised block in bytes
    pub fn size(&self) -> usize { unreachable!() 







}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iteration() {
        let blocks = vec![
            (include_str!("../../test_data/byron2.block"), 2usize),
            (include_str!("../../test_data/shelley1.block"), 4),
            (include_str!("../../test_data/mary1.block"), 14),
            (include_str!("../../test_data/allegra1.block"), 3),
            (include_str!("../../test_data/alonzo1.block"), 5),
        ];

        for (block_str, tx_count) in blocks.into_iter() {
            let cbor = hex::decode(block_str).expect("invalid hex");
            let block = MultiEraBlock::decode(&cbor).expect("invalid cbor");
            assert_eq!(block.txs().len(), tx_count);
        }
    }
}
