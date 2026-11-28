// SPDX-License-Identifier: MIT

use std::net::IpAddr;

use futures_util::stream::StreamExt;
use netlink_packet_core::{
    NetlinkMessage, NLM_F_ACK, NLM_F_CREATE, NLM_F_EXCL, NLM_F_REPLACE,
    NLM_F_REQUEST,
};
use netlink_packet_route::address::AddressMessage;

use crate::{Error, Handle};

/// A request to create a new address. This is equivalent to the `ip address
/// add` commands.
pub struct AddressAddRequest {
    handle: Handle,
    message: AddressMessage,
    replace: bool,
}

impl AddressAddRequest {
    























    /// Replace existing matching address.
    pub fn replace(self) -> Self { unreachable!() 




}

    /// Execute the request.
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 















}

    /// Return a mutable reference to the request message.
    pub fn message_mut(&mut self) -> &mut AddressMessage { unreachable!() 

}
}
