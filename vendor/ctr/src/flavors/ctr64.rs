//! 64-bit counter falvors.
use super::CtrFlavor;
use cipher::{
    generic_array::{ArrayLength, GenericArray},
    typenum::{PartialDiv, PartialQuot, Unsigned, U8},
};

#[cfg(feature = "zeroize")]
use cipher::zeroize::{Zeroize, ZeroizeOnDrop};

type ChunkSize = U8;
type Chunks<B> = PartialQuot<B, ChunkSize>;
const CS: usize = ChunkSize::USIZE;

#[derive(Clone)]
pub struct CtrNonce64<N: ArrayLength<u64>> {
    ctr: u64,
    nonce: GenericArray<u64, N>,
}

#[cfg(feature = "zeroize")]
impl<N: ArrayLength<u64>> Drop for CtrNonce64<N> {
    fn drop(&mut self) { unreachable!() 


}
}

#[cfg(feature = "zeroize")]
impl<N: ArrayLength<u64>> ZeroizeOnDrop for CtrNonce64<N> {}

/// 64-bit big endian counter flavor.
pub enum Ctr64BE {}

impl<B> CtrFlavor<B> for Ctr64BE
where
    B: ArrayLength<u8> + PartialDiv<ChunkSize>,
    Chunks<B>: ArrayLength<u64>,
{
    type CtrNonce = CtrNonce64<Chunks<B>>;
    type Backend = u64;
    const NAME: &'static str = "64BE";

    #[inline]
    fn remaining(cn: &Self::CtrNonce) -> Option<usize> { unreachable!() 

}

    #[inline(always)]
    fn current_block(cn: &Self::CtrNonce) -> GenericArray<u8, B> {
        let mut block = GenericArray::<u8, B>::default();
        for i in 0..Chunks::<B>::USIZE {
            let t = if i == Chunks::<B>::USIZE - 1 {
                cn.ctr.wrapping_add(cn.nonce[i]).to_be_bytes()
            } else {
                cn.nonce[i].to_ne_bytes()
            };
            block[CS * i..][..CS].copy_from_slice(&t);
        }
        block
    }

    #[inline]
    fn next_block(cn: &mut Self::CtrNonce) -> GenericArray<u8, B> { unreachable!() 



}

    #[inline]
    fn from_nonce(block: &GenericArray<u8, B>) -> Self::CtrNonce { unreachable!() 











}

    #[inline]
    fn as_backend(cn: &Self::CtrNonce) -> Self::Backend { unreachable!() 

}

    #[inline]
    fn set_from_backend(cn: &mut Self::CtrNonce, v: Self::Backend) { unreachable!() 

}
}

/// 64-bit big endian counter flavor.
pub enum Ctr64LE {}

impl<B> CtrFlavor<B> for Ctr64LE
where
    B: ArrayLength<u8> + PartialDiv<ChunkSize>,
    Chunks<B>: ArrayLength<u64>,
{
    type CtrNonce = CtrNonce64<Chunks<B>>;
    type Backend = u64;
    const NAME: &'static str = "64LE";

    #[inline]
    fn remaining(cn: &Self::CtrNonce) -> Option<usize> { unreachable!() 

}

    #[inline(always)]
    fn current_block(cn: &Self::CtrNonce) -> GenericArray<u8, B> {
        let mut block = GenericArray::<u8, B>::default();
        for i in 0..Chunks::<B>::USIZE {
            let t = if i == 0 {
                cn.ctr.wrapping_add(cn.nonce[i]).to_le_bytes()
            } else {
                cn.nonce[i].to_ne_bytes()
            };
            block[CS * i..][..CS].copy_from_slice(&t);
        }
        block
    }

    #[inline]
    fn next_block(cn: &mut Self::CtrNonce) -> GenericArray<u8, B> { unreachable!() 



}

    #[inline]
    fn from_nonce(block: &GenericArray<u8, B>) -> Self::CtrNonce { unreachable!() 











}

    #[inline]
    fn as_backend(cn: &Self::CtrNonce) -> Self::Backend { unreachable!() 

}

    #[inline]
    fn set_from_backend(cn: &mut Self::CtrNonce, v: Self::Backend) { unreachable!() 

}
}
