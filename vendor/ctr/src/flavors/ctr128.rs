//! 128-bit counter falvors.
use super::CtrFlavor;
use cipher::{
    generic_array::{ArrayLength, GenericArray},
    typenum::{PartialDiv, PartialQuot, Unsigned, U16},
};

#[cfg(feature = "zeroize")]
use cipher::zeroize::{Zeroize, ZeroizeOnDrop};

type ChunkSize = U16;
type Chunks<B> = PartialQuot<B, ChunkSize>;
const CS: usize = ChunkSize::USIZE;

#[derive(Clone)]
pub struct CtrNonce128<N: ArrayLength<u128>> {
    ctr: u128,
    nonce: GenericArray<u128, N>,
}

#[cfg(feature = "zeroize")]
impl<N: ArrayLength<u128>> Drop for CtrNonce128<N> {
    fn drop(&mut self) { unreachable!() 


}
}

#[cfg(feature = "zeroize")]
impl<N: ArrayLength<u128>> ZeroizeOnDrop for CtrNonce128<N> {}

/// 128-bit big endian counter flavor.
pub enum Ctr128BE {}

impl<B> CtrFlavor<B> for Ctr128BE
where
    B: ArrayLength<u8> + PartialDiv<ChunkSize>,
    Chunks<B>: ArrayLength<u128>,
{
    type CtrNonce = CtrNonce128<Chunks<B>>;
    type Backend = u128;
    const NAME: &'static str = "128BE";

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

/// 128-bit big endian counter flavor.
pub enum Ctr128LE {}

impl<B> CtrFlavor<B> for Ctr128LE
where
    B: ArrayLength<u8> + PartialDiv<ChunkSize>,
    Chunks<B>: ArrayLength<u128>,
{
    type CtrNonce = CtrNonce128<Chunks<B>>;
    type Backend = u128;
    const NAME: &'static str = "128LE";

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
