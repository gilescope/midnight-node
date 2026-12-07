//! Header: `uapi/linux/netlink.h`

use crate::prelude::*;

pub const NETLINK_ROUTE: c_int = 0;

























s! {
    pub struct sockaddr_nl {
        pub nl_family: crate::sa_family_t,
        nl_pad: Padding<c_ushort>,
        pub nl_pid: u32,
        pub nl_groups: u32,
    }

    pub struct nlmsghdr {
        pub nlmsg_len: u32,
        pub nlmsg_type: u16,
        pub nlmsg_flags: u16,
        pub nlmsg_seq: u32,
        pub nlmsg_pid: u32,
    }
}























const NLMSG_ALIGNTO: c_uint = 4;

const NLMSG_HDRLEN: c_int = NLMSG_ALIGN(size_of::<nlmsghdr>());

f! {
    pub const safe fn NLMSG_ALIGN(size: size_t) -> c_int {
        ((size + NLMSG_ALIGNTO as size_t - 1) & !(NLMSG_ALIGNTO as size_t - 1)) as c_int
    }

    pub const safe fn NLMSG_LENGTH(size: size_t) -> c_int {
        size as c_int + NLMSG_HDRLEN
    }

    pub const safe fn NLMSG_SPACE(size: size_t) -> c_int {
        NLMSG_ALIGN(NLMSG_LENGTH(size) as size_t)
    }

    pub unsafe fn NLMSG_DATA(nlh: *mut nlmsghdr) -> *mut c_void {
        nlh.cast::<c_char>()
            .wrapping_add(NLMSG_HDRLEN as usize)
            .cast::<c_void>()
    }

    pub unsafe fn NLMSG_NEXT(nlh: *mut nlmsghdr, size: &mut c_int) -> *mut nlmsghdr {
        *size -= NLMSG_ALIGN((*nlh).nlmsg_len as size_t);
        nlh.cast::<c_char>()
            .wrapping_add(NLMSG_ALIGN((*nlh).nlmsg_len as size_t) as usize)
            .cast::<nlmsghdr>()
    }

    pub unsafe fn NLMSG_OK(nlh: *const nlmsghdr, size: c_int) -> bool {
        size >= size_of::<nlmsghdr>() as c_int
            && (*nlh).nlmsg_len >= size_of::<nlmsghdr>() as c_uint
            && (*nlh).nlmsg_len <= size as c_uint
    }

    pub unsafe fn NLMSG_PAYLOAD(nlh: *const nlmsghdr, size: c_int) -> c_int {
        (*nlh).nlmsg_len as c_int - NLMSG_SPACE(size as size_t)
    }
}








s! {
    pub struct nlmsgerr {
        pub error: c_int,
        pub msg: nlmsghdr,
    }
}














s! {
    pub struct nl_pktinfo {
        pub group: u32,
    }

    pub struct nl_mmap_req {
        pub nm_block_size: c_uint,
        pub nm_block_nr: c_uint,
        pub nm_frame_size: c_uint,
        pub nm_frame_nr: c_uint,
    }

    pub struct nl_mmap_hdr {
        pub nm_status: c_uint,
        pub nm_len: c_uint,
        pub nm_group: u32,
        pub nm_pid: u32,
        pub nm_uid: u32,
        pub nm_gid: u32,
    }
}

s! {
    pub struct nlattr {
        pub nla_len: u16,
        pub nla_type: u16,
    }
}





pub const NLA_ALIGNTO: c_int = 4;

f! {
    pub unsafe fn NLA_ALIGN(len: c_int) -> c_int {
        return ((len) + NLA_ALIGNTO - 1) & !(NLA_ALIGNTO - 1);
    }
}
