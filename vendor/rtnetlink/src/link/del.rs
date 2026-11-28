// SPDX-License-Identifier: MIT

use futures_util::stream::StreamExt;
use netlink_packet_core::{NetlinkMessage, NLM_F_ACK, NLM_F_REQUEST};
use netlink_packet_route::link::LinkMessage;

use crate::{Error, Handle};

pub struct LinkDelRequest {
    handle: Handle,
    message: LinkMessage,
}

impl LinkDelRequest {
    





    pub fn new_with_message(handle: Handle, message: LinkMessage) -> Self { unreachable!() 

}

    /// Execute the request
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 













}

    /// Return a mutable reference to the request
    pub fn message_mut(&mut self) -> &mut LinkMessage { unreachable!() 

}
}
