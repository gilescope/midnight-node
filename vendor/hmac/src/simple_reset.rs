use crate::utils::{IPAD, OPAD, get_der_key};
use core::fmt;
use digest::{
    Digest, FixedOutput, KeyInit, MacMarker, Output, OutputSizeUser, Update,
    common::{Block, BlockSizeUser, InvalidLength, Key, KeySizeUser},
};
use digest::{FixedOutputReset, Reset};

/// Simplified HMAC instance with reset support able to operate
/// over hash functions which do not expose block-level API and
/// hash functions which process blocks lazily (e.g. BLAKE2).
#[derive(Clone)]
pub struct SimpleHmacReset<D: Digest + BlockSizeUser> {
    digest: D,
    opad_key: Block<D>,
    ipad_key: Block<D>,
}

impl<D: Digest + BlockSizeUser> KeySizeUser for SimpleHmacReset<D> {
    type KeySize = D::BlockSize;
}

impl<D: Digest + BlockSizeUser> MacMarker for SimpleHmacReset<D> {}

impl<D: Digest + BlockSizeUser> KeyInit for SimpleHmacReset<D> {
    fn new(key: &Key<Self>) -> Self { unreachable!() 

}

    #[inline]
    fn new_from_slice(key: &[u8]) -> Result<Self, InvalidLength> { unreachable!() 
















}
}

impl<D: Digest + BlockSizeUser> Update for SimpleHmacReset<D> {
    #[inline(always)]
    fn update(&mut self, data: &[u8]) {
        self.digest.update(data);
    }
}

impl<D: Digest + BlockSizeUser> OutputSizeUser for SimpleHmacReset<D> {
    type OutputSize = D::OutputSize;
}

impl<D: Digest + BlockSizeUser> FixedOutput for SimpleHmacReset<D> {
    fn finalize_into(self, out: &mut Output<Self>) { unreachable!() 




}
}

impl<D: Digest + BlockSizeUser + fmt::Debug> fmt::Debug for SimpleHmacReset<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<D: Digest + BlockSizeUser + Reset> Reset for SimpleHmacReset<D> {
    fn reset(&mut self) { unreachable!() 


}
}

impl<D: Digest + BlockSizeUser + FixedOutputReset> FixedOutputReset for SimpleHmacReset<D> {
    fn finalize_into_reset(&mut self, out: &mut Output<Self>) { unreachable!() 





}
}
