// SPDX-License-Identifier: MIT

use futures_util::stream::StreamExt;
use netlink_packet_core::{NetlinkMessage, NLM_F_ACK, NLM_F_REQUEST};
use netlink_packet_route::address::AddressMessage;

use crate::{Error, Handle};

pub struct AddressDelRequest {
    handle: Handle,
    message: AddressMessage,
}

impl AddressDelRequest {
    



    /// Execute the request
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 













}

    pub fn message_mut(&mut self) -> &mut AddressMessage { unreachable!() 

}
}
