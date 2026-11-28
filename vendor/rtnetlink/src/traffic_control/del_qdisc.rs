// SPDX-License-Identifier: MIT

use futures_util::stream::StreamExt;
use netlink_packet_core::{NetlinkMessage, NLM_F_ACK, NLM_F_REQUEST};
use netlink_packet_route::{tc::TcMessage, RouteNetlinkMessage};

use crate::{try_nl, Error, Handle};

#[derive(Debug, Clone)]
pub struct QDiscDelRequest {
    handle: Handle,
    message: TcMessage,
}

impl QDiscDelRequest {
    pub(crate) fn new(handle: Handle, message: TcMessage) -> Self { unreachable!() 

}

    // Execute the request
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 















}

    /// Return a mutable reference to the request
    pub fn message_mut(&mut self) -> &mut TcMessage { unreachable!() 

}
}
