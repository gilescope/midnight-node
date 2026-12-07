//! Header: `include/uapi/asm-generic/socket.h`

use crate::prelude::*;

pub const SOL_SOCKET: c_int = 1;


pub const SO_REUSEADDR: c_int = 2;
pub const SO_TYPE: c_int = 3;
pub const SO_ERROR: c_int = 4;

pub const SO_BROADCAST: c_int = 6;
pub const SO_SNDBUF: c_int = 7;
pub const SO_RCVBUF: c_int = 8;
pub const SO_SNDBUFFORCE: c_int = 32;
pub const SO_RCVBUFFORCE: c_int = 33;
pub const SO_KEEPALIVE: c_int = 9;
pub const SO_OOBINLINE: c_int = 10;

pub const SO_PRIORITY: c_int = 12;
pub const SO_LINGER: c_int = 13;

pub const SO_REUSEPORT: c_int = 15;

cfg_if! {
    if #[cfg(not(any(target_arch = "powerpc", target_arch = "powerpc64")))] {
        // powerpc only differs in these
        pub const SO_PASSCRED: c_int = 16;
        pub const SO_PEERCRED: c_int = 17;
        pub const SO_RCVLOWAT: c_int = 18;
        pub const SO_SNDLOWAT: c_int = 19;
        const SO_RCVTIMEO_OLD: c_int = 20;
        const SO_SNDTIMEO_OLD: c_int = 21;
    } else {
        use super::{
            SO_RCVTIMEO_OLD,
            SO_SNDTIMEO_OLD,
        };
    }
}

// Security levels - as per NRL IPv6 - don't actually do anything




pub const SO_BINDTODEVICE: c_int = 25;

// Socket filtering
pub const SO_ATTACH_FILTER: c_int = 26;





pub const SO_ACCEPTCONN: c_int = 30;




pub const SO_MARK: c_int = 36;

pub const SO_PROTOCOL: c_int = 38;
pub const SO_DOMAIN: c_int = 39;







// Instruct lower device to use last 4-bytes of skb data as FCS












pub const SO_INCOMING_CPU: c_int = 49;











pub const SO_MEMINFO: c_int = 55;



pub const SO_COOKIE: c_int = 57;







pub const SO_TXTIME: c_int = 61;
pub const SCM_TXTIME: c_int = SO_TXTIME;

pub const SO_BINDTOIFINDEX: c_int = 62;

const SO_TIMESTAMP_OLD: c_int = 29;
const SO_TIMESTAMPNS_OLD: c_int = 35;
const SO_TIMESTAMPING_OLD: c_int = 37;

cfg_if! {
    // Some of these platforms in CI already have these constants.
    // But they may still not have those _OLD ones.
    if #[cfg(all(
        any(
            target_arch = "x86",
            target_arch = "x86_64",
            target_arch = "arm",
            target_arch = "aarch64",
            target_arch = "csky",
            target_arch = "loongarch64"
        ),
        not(any(target_env = "musl", target_env = "ohos"))
    ))] {
        pub const SO_TIMESTAMP_NEW: c_int = 63;
        pub const SO_TIMESTAMPNS_NEW: c_int = 64;
        pub const SO_TIMESTAMPING_NEW: c_int = 65;

        pub const SO_RCVTIMEO_NEW: c_int = 66;
        pub const SO_SNDTIMEO_NEW: c_int = 67;
    } else if #[cfg(not(any(
        target_pointer_width = "64",
        all(target_arch = "x86_64", target_pointer_width = "32")
    )))] {
        // Otherwise the constants are nonpublic. Only used on platforms with legacy 32-bit
        // `time_t`.
        const SO_TIMESTAMP_NEW: c_int = 63;
        const SO_TIMESTAMPNS_NEW: c_int = 64;
        const SO_TIMESTAMPING_NEW: c_int = 65;

        const SO_RCVTIMEO_NEW: c_int = 66;
        const SO_SNDTIMEO_NEW: c_int = 67;
    }
}

pub const SO_DETACH_REUSEPORT_BPF: c_int = 68;

pub const SO_PREFER_BUSY_POLL: c_int = 69;
pub const SO_BUSY_POLL_BUDGET: c_int = 70;


















pub const SO_DEVMEM_DONTNEED: c_int = 80;

cfg_if! {
    if #[cfg(any(
        target_pointer_width = "64",
        all(target_arch = "x86_64", target_pointer_width = "32")
    ))] {
        pub const SO_TIMESTAMP: c_int = SO_TIMESTAMP_OLD;
        pub const SO_TIMESTAMPNS: c_int = SO_TIMESTAMPNS_OLD;
        pub const SO_TIMESTAMPING: c_int = SO_TIMESTAMPING_OLD;

        pub const SO_RCVTIMEO: c_int = SO_RCVTIMEO_OLD;
        pub const SO_SNDTIMEO: c_int = SO_SNDTIMEO_OLD;
    } else {
        #[allow(deprecated)]
        const TIME_T_LONG: bool = size_of::<crate::time_t>() == size_of::<c_long>();

        pub const SO_TIMESTAMP: c_int = if TIME_T_LONG {
            SO_TIMESTAMP_OLD
        } else {
            SO_TIMESTAMP_NEW
        };
        pub const SO_TIMESTAMPNS: c_int = if TIME_T_LONG {
            SO_TIMESTAMPNS_OLD
        } else {
            SO_TIMESTAMPNS_NEW
        };
        pub const SO_TIMESTAMPING: c_int = if TIME_T_LONG {
            SO_TIMESTAMPING_OLD
        } else {
            SO_TIMESTAMPING_NEW
        };

        pub const SO_RCVTIMEO: c_int = if TIME_T_LONG {
            SO_RCVTIMEO_OLD
        } else {
            SO_RCVTIMEO_NEW
        };
        pub const SO_SNDTIMEO: c_int = if TIME_T_LONG {
            SO_SNDTIMEO_OLD
        } else {
            SO_SNDTIMEO_NEW
        };
    }
}




