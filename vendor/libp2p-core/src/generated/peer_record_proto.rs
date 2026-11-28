// Automatically generated rust module for 'peer_record.proto' file

#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(unused_imports)]
#![allow(unknown_lints)]
#![allow(clippy::all)]
#![cfg_attr(rustfmt, rustfmt_skip)]


use quick_protobuf::{MessageInfo, MessageRead, MessageWrite, BytesReader, Writer, WriterBackend, Result};
use quick_protobuf::sizeofs::*;
use super::*;

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct PeerRecord {
    pub peer_id: Vec<u8>,
    pub seq: u64,
    pub addresses: Vec<peer_record_proto::mod_PeerRecord::AddressInfo>,
}

impl<'a> MessageRead<'a> for PeerRecord {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> { unreachable!() 











}
}

impl MessageWrite for PeerRecord {
    fn get_size(&self) -> usize { unreachable!() 




}

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> { unreachable!() 




}
}

pub mod mod_PeerRecord {

use super::*;

#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct AddressInfo {
    pub multiaddr: Vec<u8>,
}

impl<'a> MessageRead<'a> for AddressInfo {
    fn from_reader(r: &mut BytesReader, bytes: &'a [u8]) -> Result<Self> { unreachable!() 









}
}

impl MessageWrite for AddressInfo {
    fn get_size(&self) -> usize { unreachable!() 


}

    fn write_message<W: WriterBackend>(&self, w: &mut Writer<W>) -> Result<()> { unreachable!() 


}
}

}

