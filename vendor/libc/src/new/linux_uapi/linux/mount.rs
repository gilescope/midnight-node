//! Header: `uapi/linux/mount.h`

use crate::prelude::*;








pub const OPEN_TREE_NAMESPACE: c_uint = 0x02;


















c_enum! {
    pub enum fsconfig_command {
        pub FSCONFIG_SET_FLAG,
        pub FSCONFIG_SET_STRING,
        pub FSCONFIG_SET_BINARY,
        pub FSCONFIG_SET_PATH,
        pub FSCONFIG_SET_PATH_EMPTY,
        pub FSCONFIG_SET_FD,
        pub FSCONFIG_CMD_CREATE,
        pub FSCONFIG_CMD_RECONFIGURE,
        pub FSCONFIG_CMD_CREATE_EXCL,
    }
}















s! {
    pub struct mount_attr {
        pub attr_set: crate::__u64,
        pub attr_clr: crate::__u64,
        pub propagation: crate::__u64,
        pub userns_fd: crate::__u64,
    }
}


