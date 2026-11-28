use std::{convert::TryInto, fmt::Debug};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Repr<const T: usize>(
    #[cfg_attr(feature = "serde", serde(with = "serde_arrays"))] [u8; T],
);

impl<const T: usize> Repr<T> {
    pub fn inner(&self) -> &[u8; T] { unreachable!() 

}
}

impl<const T: usize> From<[u8; T]> for Repr<T> {
    fn from(bytes: [u8; T]) -> Self {
        Self(bytes)
    }
}

impl<const T: usize> From<&[u8]> for Repr<T> {
    fn from(bytes: &[u8]) -> Self { unreachable!() 

}
}

impl<const T: usize> From<Repr<T>> for [u8; T] {
    fn from(repr: Repr<T>) -> Self { unreachable!() 

}
}

impl<const T: usize> Default for Repr<T> {
    fn default() -> Self { unreachable!() 

}
}

impl<const T: usize> AsMut<[u8]> for Repr<T> {
    fn as_mut(&mut self) -> &mut [u8] { unreachable!() 

}
}

impl<const T: usize> AsRef<[u8]> for Repr<T> {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl<const T: usize> std::ops::Index<std::ops::Range<usize>> for Repr<T> {
    type Output = [u8];

    fn index(&self, range: std::ops::Range<usize>) -> &Self::Output { unreachable!() 

}
}

impl<const T: usize> std::ops::Index<usize> for Repr<T> {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<const T: usize> std::ops::Index<std::ops::RangeTo<usize>> for Repr<T> {
    type Output = [u8];

    fn index(&self, range: std::ops::RangeTo<usize>) -> &Self::Output { unreachable!() 

}
}

impl<const T: usize> std::ops::Index<std::ops::RangeFrom<usize>> for Repr<T> {
    type Output = [u8];

    fn index(&self, range: std::ops::RangeFrom<usize>) -> &Self::Output { unreachable!() 

}
}

impl<const T: usize> std::ops::IndexMut<std::ops::Range<usize>> for Repr<T> {
    fn index_mut(&mut self, range: std::ops::Range<usize>) -> &mut Self::Output { unreachable!() 

}
}

// Re-export SerdeObject from serde_traits to avoid duplication
pub use crate::serde_traits::SerdeObject;

pub mod endian {
    use std::convert::TryInto;

    pub trait EndianRepr: Sized {
        const ENDIAN: Endian;

        fn to_bytes(&self) -> Vec<u8>;

        fn from_bytes(x: &[u8]) -> subtle::CtOption<Self>;
    }

    pub enum Endian {
        LE,
        BE,
    }

    impl Endian {
        pub fn to_bytes(&self, res: &mut [u8], el: &[u64]) {
            match self {
                Endian::LE => {
                    el.iter().enumerate().for_each(|(i, limb)| {
                        let off = i * 8;
                        res[off..off + 8].copy_from_slice(&limb.to_le_bytes());
                    });
                }
                Endian::BE => {
                    el.iter().rev().enumerate().for_each(|(i, limb)| {
                        let off = i * 8;
                        res[off..off + 8].copy_from_slice(&limb.to_be_bytes());
                    });
                }
            }
        }

        pub fn from_bytes(&self, res: &[u8], el: &mut [u64]) { unreachable!() 














}
    }
}

#[allow(dead_code)]
pub(crate) enum CompressedFlagConfig {
    // NOTE: if needed we can add fields for bit positions

    // Secp256k1, Secp256r1 curves should be encoded with
    Extra, // sign: 0 identity: 1

    // Pasta curves should be encoded with
    // SingleSpare, // sign: 0

    // BN254 curve should be encoded with
    TwoSpare, // sign: 0, identity: 1

    // BLS12-{381, 377} curves should be encoded with
    ThreeSpare, // is_compressed: 0, sign: 1, identity: 2
}

impl CompressedFlagConfig {
    pub(crate) const fn has_extra_byte(&self) -> bool {
        matches!(self, CompressedFlagConfig::Extra)
    }
}

pub(crate) struct Flag {}

impl Flag {
    fn flag(pos: u8) -> u8 { unreachable!() 

}

    fn set(pos: u8, value: bool, flag_byte: &mut u8) { unreachable!() 

}

    fn get(pos: u8, flag_byte: &mut u8) -> subtle::Choice { unreachable!() 




}
}

pub(crate) trait Compressed<C: crate::CurveAffine>:
    Debug + Copy + Default + AsRef<[u8]> + AsMut<[u8]> + Send + Sync + 'static
where
    C::Base: crate::serde::endian::EndianRepr,
{
    const CONFIG: CompressedFlagConfig;

    fn flag_byte(&mut self) -> &mut u8 { unreachable!() 











}

    fn sign(y: &C) -> subtle::Choice;

    fn resolve(x: C::Base, sign: subtle::Choice) -> subtle::CtOption<C>;

    fn pos_sign() -> u8 { unreachable!() 





}

    fn pos_compressed() -> Option<u8> { unreachable!() 




}

    fn pos_idetity() -> Option<u8> { unreachable!() 





}

    fn set_sign(&mut self, c: &C) { unreachable!() 



}

    fn set_compressed(&mut self) { unreachable!() 



}

    fn set_identity(&mut self, c: &C) { unreachable!() 



}

    fn get_sign(&mut self) -> subtle::Choice { unreachable!() 

}

    fn get_is_compressed(&mut self) -> Option<subtle::Choice> { unreachable!() 

}

    fn get_is_identity(&mut self) -> Option<subtle::Choice> { unreachable!() 

}

    #[allow(dead_code)]
    fn set_flags(&mut self, c: &C) { unreachable!() 



}

    fn encode(c: &C) -> Self { unreachable!() 
















}

    fn decode(mut self) -> subtle::CtOption<C> { unreachable!() 




















































}
}
