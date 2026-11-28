use std::ops::Deref;
use std::ops::DerefMut;
use std::ops::Drop;
use std::{ptr, sync::atomic};

/// Vec that is zeroed when dropped
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeVec {
    pub inner: Vec<u8>,
}

impl SafeVec {
    pub fn new(inner: Vec<u8>) -> SafeVec { unreachable!() 

}

    pub fn inner_mut(&mut self) -> &mut Vec<u8> { unreachable!() 

}
}

impl Drop for SafeVec {
    fn drop(&mut self) { unreachable!() 








}
}

impl Deref for SafeVec {
    type Target = [u8];

    fn deref(&self) -> &[u8] { unreachable!() 

}
}

impl DerefMut for SafeVec {
    fn deref_mut(&mut self) -> &mut [u8] { unreachable!() 

}
}
