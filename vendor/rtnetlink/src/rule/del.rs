// SPDX-License-Identifier: MIT

use futures_util::stream::StreamExt;
use netlink_packet_core::{NetlinkMessage, NLM_F_ACK, NLM_F_REQUEST};
use netlink_packet_route::rule::RuleMessage;

use crate::{Error, Handle};

#[derive(Debug, Clone)]
pub struct RuleDelRequest {
    handle: Handle,
    message: RuleMessage,
}

impl RuleDelRequest {
    



    /// Execute the request
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 













}

    pub fn message_mut(&mut self) -> &mut RuleMessage { unreachable!() 

}
}
