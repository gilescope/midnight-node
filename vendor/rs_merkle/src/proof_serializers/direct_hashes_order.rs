use crate::{prelude::*, Error, Hasher, MerkleProof, MerkleProofSerializer};
use core::convert::TryFrom;

/// Serializes proof data to bytes with a direct hash order - hashes are concatenated from
/// left to right, bottom to top.
pub struct DirectHashesOrder {}

impl MerkleProofSerializer for DirectHashesOrder {
    fn serialize<T: Hasher>(proof: &MerkleProof<T>) -> Vec<u8> { unreachable!() 







}

    fn deserialize<T: Hasher>(bytes: &[u8]) -> Result<MerkleProof<T>, Error> { unreachable!() 























}
}
