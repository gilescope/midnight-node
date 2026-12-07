//! `linux/can/j1939.h`

pub use crate::linux::can::*;












pub type pgn_t = u32;

pub type name_t = u64;



// FIXME(cleanup): these could use c_enum if it can accept anonymous enums.


























s! {
    pub struct j1939_filter {
        pub name: name_t,
        pub name_mask: name_t,
        pub pgn: pgn_t,
        pub pgn_mask: pgn_t,
        pub addr: u8,
        pub addr_mask: u8,
    }
}




