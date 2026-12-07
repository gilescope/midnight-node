//! Header: `uapi/linux/if_packet.h`

use crate::prelude::*;

s! {
    #[deprecated(since = "0.2.70", note = "sockaddr_ll type should be used instead")]
    pub struct sockaddr_pkt {
        pub spkt_family: c_ushort,
        pub spkt_device: [c_uchar; 14],
        pub spkt_protocol: c_ushort,
    }
}































pub const PACKET_IGNORE_OUTGOING: c_int = 23;















s! {
    pub struct tpacket_stats {
        pub tp_packets: c_uint,
        pub tp_drops: c_uint,
    }

    pub struct tpacket_stats_v3 {
        pub tp_packets: c_uint,
        pub tp_drops: c_uint,
        pub tp_freeze_q_cnt: c_uint,
    }

    #[repr(align(8))]
    pub struct tpacket_rollover_stats {
        pub tp_all: crate::__u64,
        pub tp_huge: crate::__u64,
        pub tp_failed: crate::__u64,
    }

    pub struct tpacket_auxdata {
        pub tp_status: u32,
        pub tp_len: u32,
        pub tp_snaplen: u32,
        pub tp_mac: u16,
        pub tp_net: u16,
        pub tp_vlan_tci: u16,
        pub tp_vlan_tpid: u16,
    }
}






















s! {
    pub struct tpacket_hdr {
        pub tp_status: c_ulong,
        pub tp_len: c_uint,
        pub tp_snaplen: c_uint,
        pub tp_mac: c_ushort,
        pub tp_net: c_ushort,
        pub tp_sec: c_uint,
        pub tp_usec: c_uint,
    }
}

pub const TPACKET_ALIGNMENT: usize = 16;
f! {
    pub unsafe fn TPACKET_ALIGN(x: usize) -> usize {
        (x + TPACKET_ALIGNMENT - 1) & !(TPACKET_ALIGNMENT - 1)
    }
}




s! {
    pub struct tpacket2_hdr {
        pub tp_status: u32,
        pub tp_len: u32,
        pub tp_snaplen: u32,
        pub tp_mac: u16,
        pub tp_net: u16,
        pub tp_sec: u32,
        pub tp_nsec: u32,
        pub tp_vlan_tci: u16,
        pub tp_vlan_tpid: u16,
        pub tp_padding: [u8; 4],
    }

    pub struct tpacket_hdr_variant1 {
        pub tp_rxhash: u32,
        pub tp_vlan_tci: u32,
        pub tp_vlan_tpid: u16,
        pub tp_padding: u16,
    }

    pub struct tpacket3_hdr {
        pub tp_next_offset: u32,
        pub tp_sec: u32,
        pub tp_nsec: u32,
        pub tp_snaplen: u32,
        pub tp_len: u32,
        pub tp_status: u32,
        pub tp_mac: u16,
        pub tp_net: u16,
        pub hv1: tpacket_hdr_variant1,
        pub tp_padding: [u8; 8],
    }

    pub struct tpacket_bd_ts {
        pub ts_sec: c_uint,
        pub ts_usec: c_uint,
    }

    #[repr(align(8))]
    pub struct tpacket_hdr_v1 {
        pub block_status: u32,
        pub num_pkts: u32,
        pub offset_to_first_pkt: u32,
        pub blk_len: u32,
        pub seq_num: crate::__u64,
        pub ts_first_pkt: tpacket_bd_ts,
        pub ts_last_pkt: tpacket_bd_ts,
    }
}

s_no_extra_traits! {
    pub union tpacket_bd_header_u {
        pub bh1: tpacket_hdr_v1,
    }

    pub struct tpacket_block_desc {
        pub version: u32,
        pub offset_to_priv: u32,
        pub hdr: tpacket_bd_header_u,
    }
}








e! {
    #[repr(u32)]
    pub enum tpacket_versions {
        TPACKET_V1,
        TPACKET_V2,
        TPACKET_V3,
    }
}

s! {
    pub struct tpacket_req {
        pub tp_block_size: c_uint,
        pub tp_block_nr: c_uint,
        pub tp_frame_size: c_uint,
        pub tp_frame_nr: c_uint,
    }

    pub struct tpacket_req3 {
        pub tp_block_size: c_uint,
        pub tp_block_nr: c_uint,
        pub tp_frame_size: c_uint,
        pub tp_frame_nr: c_uint,
        pub tp_retire_blk_tov: c_uint,
        pub tp_sizeof_priv: c_uint,
        pub tp_feature_req_word: c_uint,
    }
}

s_no_extra_traits! {
    pub union tpacket_req_u {
        pub req: tpacket_req,
        pub req3: tpacket_req3,
    }
}

s! {
    pub struct packet_mreq {
        pub mr_ifindex: c_int,
        pub mr_type: c_ushort,
        pub mr_alen: c_ushort,
        pub mr_address: [c_uchar; 8],
    }

    pub struct fanout_args {
        #[cfg(target_endian = "little")]
        pub id: u16,
        pub type_flags: u16,
        #[cfg(target_endian = "big")]
        pub id: u16,
        pub max_num_members: u32,
    }
}




