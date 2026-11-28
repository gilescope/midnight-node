// SPDX-License-Identifier: MIT

use futures_util::stream::StreamExt;
use netlink_packet_core::{
    NetlinkMessage, NetlinkPayload, NLM_F_ACK, NLM_F_REQUEST,
};
use netlink_packet_route::route::RouteMessage;

use crate::{Error, Handle};

#[derive(Debug, Clone)]
pub struct RouteDelRequest {
    handle: Handle,
    message: RouteMessage,
}

impl RouteDelRequest {
    



    /// Execute the request
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 















}

    pub fn message_mut(&mut self) -> &mut RouteMessage { unreachable!() 

}
}
