use crate::{prelude::*, Error, Hasher, MerkleProof, MerkleProofSerializer};
use core::convert::TryFrom;

/// Serializes proof data to bytes with a reverse hash order - hashes are concatenated from
/// top to bottom, right to left.
pub struct ReverseHashesOrder {}

impl MerkleProofSerializer for ReverseHashesOrder {
    fn serialize<T: Hasher>(proof: &MerkleProof<T>) -> Vec<u8> { unreachable!() 









}

    fn deserialize<T: Hasher>(bytes: &[u8]) -> Result<MerkleProof<T>, Error> { unreachable!() 

























}
}
