use alloc::collections::VecDeque;
#[cfg(feature = "std")]
use std::io;

use super::Buf;

impl Buf for VecDeque<u8> {
    fn remaining(&self) -> usize { unreachable!() 

}

    fn chunk(&self) -> &[u8] { unreachable!() 






}

    #[cfg(feature = "std")]
    fn chunks_vectored<'a>(&'a self, dst: &mut [io::IoSlice<'a>]) -> usize { unreachable!() 












}

    fn advance(&mut self, cnt: usize) { unreachable!() 

}
}
