#![allow(clippy::undocumented_unsafe_blocks)]

#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;
use core::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not};

#[derive(Copy, Clone, Debug)]
#[repr(transparent)]
pub struct Block(pub(super) __m128i);

impl Block {
    #[inline]
    pub fn is_empty(self) -> bool { unreachable!() 








}

    #[inline]
    pub fn andnot(self, other: Self) -> Self { unreachable!() 

}
}

impl Not for Block {
    type Output = Block;
    #[inline]
    fn not(self) -> Self::Output { unreachable!() 

}
}

impl BitAnd for Block {
    type Output = Block;
    #[inline]
    fn bitand(self, other: Self) -> Self::Output { unreachable!() 

}
}

impl BitAndAssign for Block {
    #[inline]
    fn bitand_assign(&mut self, other: Self) { unreachable!() 



}
}

impl BitOr for Block {
    type Output = Block;
    #[inline]
    fn bitor(self, other: Self) -> Self::Output { unreachable!() 

}
}

impl BitOrAssign for Block {
    #[inline]
    fn bitor_assign(&mut self, other: Self) { unreachable!() 



}
}

impl BitXor for Block {
    type Output = Block;
    #[inline]
    fn bitxor(self, other: Self) -> Self::Output { unreachable!() 

}
}

impl BitXorAssign for Block {
    #[inline]
    fn bitxor_assign(&mut self, other: Self) { unreachable!() 

}
}

impl PartialEq for Block {
    #[inline]
    fn eq(&self, other: &Self) -> bool { unreachable!() 











}
}
