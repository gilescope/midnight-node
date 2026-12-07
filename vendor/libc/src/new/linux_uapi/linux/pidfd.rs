//! Header: `uapi/linux/pidfd.h`

use crate::prelude::*;
use crate::{
    Ioctl,
    _IO,
    _IOWR,
};

/* Flags for pidfd_open().  */
pub const PIDFD_NONBLOCK: c_uint = crate::O_NONBLOCK as c_uint;


/* Flags for pidfd_send_signal(). */




/* Flags for pidfd_info. */







s! {
    #[non_exhaustive]
    pub struct pidfd_info {
        pub mask: crate::__u64,
        pub cgroupid: crate::__u64,
        pub pid: crate::__u32,
        pub tgid: crate::__u32,
        pub ppid: crate::__u32,
        pub ruid: crate::__u32,
        pub rgid: crate::__u32,
        pub euid: crate::__u32,
        pub egid: crate::__u32,
        pub suid: crate::__u32,
        pub sgid: crate::__u32,
        pub fsuid: crate::__u32,
        pub fsgid: crate::__u32,
        pub exit_code: crate::__s32,
    }
}














