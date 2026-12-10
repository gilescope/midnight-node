//! Header: `linux/futex.h`

use crate::prelude::*;

pub const FUTEX_WAIT: c_int = 0;
pub const FUTEX_WAKE: c_int = 1;













pub const FUTEX_PRIVATE_FLAG: c_int = 128;

pub const FUTEX_ROBUST_UNLOCK: c_int = 512;
pub const FUTEX_ROBUST_LIST32: c_int = 1024;






pub const FUTEX2_SIZE_U32: c_int = 0x02;





#[deprecated(
    since = "0.2.187",
    note = "UAPI headers indicate this should not be used"
)]
pub const FUTEX_32: c_int = FUTEX2_SIZE_U32;



s! {
    pub struct futex_waitv {
        pub val: crate::__u64,
        pub uaddr: crate::__u64,
        pub flags: crate::__u32,
        __reserved: Padding<crate::__u32>,
    }
}






















