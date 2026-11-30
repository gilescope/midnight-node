use crate::{c_size_t, c_uint, c_ulong, sys_mmap, sys_munmap, Error, FdRef};
use core::ffi::c_void;

pub struct Mmap {
    pointer: *mut c_void,
    length: usize,
}

unsafe impl Send for Mmap {}
unsafe impl Sync for Mmap {}

impl Mmap {
    pub unsafe fn map(
        address: *mut c_void,
        length: c_size_t,
        protection: c_uint,
        flags: c_uint,
        fd: Option<FdRef>,
        offset: c_ulong,
    ) -> Result<Self, Error> { unreachable!() 


}

    fn unmap_inplace(&mut self) -> Result<(), Error> { unreachable!() 










}

    pub fn unmap(mut self) -> Result<(), Error> { unreachable!() 

}

    #[inline]
    pub fn as_ptr(&self) -> *const c_void { unreachable!() 

}

    #[inline]
    pub fn as_mut_ptr(&self) -> *mut c_void { unreachable!() 

}

    #[inline]
    pub fn as_slice(&self) -> &[u8] { unreachable!() 

}

    #[inline]
    pub fn as_slice_mut(&mut self) -> &mut [u8] { unreachable!() 

}

    #[inline]
    pub fn len(&self) -> usize { unreachable!() 

}
}

impl Default for Mmap {
    fn default() -> Self { unreachable!() 




}
}

impl Drop for Mmap {
    fn drop(&mut self) { unreachable!() 

}
}
