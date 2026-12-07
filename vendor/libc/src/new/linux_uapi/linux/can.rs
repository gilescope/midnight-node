//! Header: `uapi/linux/can.h`

pub(crate) mod bcm;
pub(crate) mod error;
pub(crate) mod j1939;
pub(crate) mod netlink;
pub(crate) mod raw;

use crate::prelude::*;










pub type canid_t = u32;








pub const CAN_MAX_DLEN: usize = 8;


pub const CANFD_MAX_DLEN: usize = 64;





pub const CANXL_MAX_DLEN: usize = 2048;

s2! {
    #[repr(align(8))]
    pub struct can_frame {
        pub can_id: canid_t,
        // FIXME(1.0): this field was renamed to `len` in Linux 5.11
        pub can_dlc: u8,
        __pad: Padding<u8>,
        __res0: Padding<u8>,
        pub len8_dlc: u8,
        pub data: [u8; CAN_MAX_DLEN],
    }
}



pub const CANFD_FDF: c_int = 0x04;

s2! {
    #[repr(align(8))]
    pub struct canfd_frame {
        pub can_id: canid_t,
        pub len: u8,
        pub flags: u8,
        __res0: Padding<u8>,
        __res1: Padding<u8>,
        #[custom_default([0; CANFD_MAX_DLEN])]
        pub data: [u8; CANFD_MAX_DLEN],
    }
}




s2! {
    #[exhaustive]
    pub struct canxl_frame {
        pub prio: canid_t,
        pub flags: u8,
        pub sdt: u8,
        pub len: u16,
        pub af: u32,
        #[custom_default([0; CANXL_MAX_DLEN])]
        pub data: [u8; CANXL_MAX_DLEN],
    }
}




// FIXME(offset_of): use `core::mem::offset_of!` once that is available
// https://github.com/rust-lang/rfcs/pull/3308
// pub const CANXL_HDR_SIZE: usize = core::mem::offset_of!(canxl_frame, data);
pub const CANXL_HDR_SIZE: usize = 12;














s_no_extra_traits2! {
    #[exhaustive]
    pub struct sockaddr_can {
        pub can_family: crate::sa_family_t,
        pub can_ifindex: c_int,
        #[custom_default(unsafe { mem::zeroed::<__c_anonymous_sockaddr_can_can_addr>() })]
        pub can_addr: __c_anonymous_sockaddr_can_can_addr,
    }

    pub union __c_anonymous_sockaddr_can_can_addr {
        pub tp: __c_anonymous_sockaddr_can_tp,
        pub j1939: __c_anonymous_sockaddr_can_j1939,
    }
}

s2! {
    #[exhaustive]
    pub struct __c_anonymous_sockaddr_can_tp {
        pub rx_id: canid_t,
        pub tx_id: canid_t,
    }

    #[exhaustive]
    pub struct __c_anonymous_sockaddr_can_j1939 {
        pub name: u64,
        pub pgn: u32,
        pub addr: u8,
    }

    #[exhaustive]
    pub struct can_filter {
        pub can_id: canid_t,
        pub can_mask: canid_t,
    }
}


