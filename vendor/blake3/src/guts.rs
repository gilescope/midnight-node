//! Deprecated in favor of [`hazmat`](crate::hazmat)

pub use crate::{BLOCK_LEN, CHUNK_LEN};

#[derive(Clone, Debug)]
pub struct ChunkState(crate::ChunkState);

impl ChunkState {
    // Currently this type only supports the regular hash mode. If an
    // incremental user needs keyed_hash or derive_key, we can add that.
    pub fn new(chunk_counter: u64) -> Self { unreachable!() 






}

    #[inline]
    pub fn len(&self) -> usize { unreachable!() 

}

    #[inline]
    pub fn update(&mut self, input: &[u8]) -> &mut Self { unreachable!() 


}

    pub fn finalize(&self, is_root: bool) -> crate::Hash { unreachable!() 






}
}

// As above, this currently assumes the regular hash mode. If an incremental
// user needs keyed_hash or derive_key, we can add that.
pub fn parent_cv(
    left_child: &crate::Hash,
    right_child: &crate::Hash,
    is_root: bool,
) -> crate::Hash { unreachable!() 












}
