// SPDX-License-Identifier: MIT

use futures_util::stream::StreamExt;
use netlink_packet_core::{
    NetlinkMessage, NetlinkPayload, NLM_F_ACK, NLM_F_APPEND, NLM_F_CREATE,
    NLM_F_EXCL, NLM_F_REQUEST,
};
use netlink_packet_route::{
    link::{LinkAttribute, LinkMessage, Prop},
    RouteNetlinkMessage,
};

use crate::{Error, Handle};

pub struct LinkNewPropRequest {
    handle: Handle,
    message: LinkMessage,
}

impl LinkNewPropRequest {
    pub(crate) fn new(handle: Handle, index: u32) -> Self { unreachable!() 



}

    /// Execute the request
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 



















}

    /// Return a mutable reference to the request
    pub fn message_mut(&mut self) -> &mut LinkMessage { unreachable!() 

}

    /// Add alternative name to the link. This is equivalent to `ip link
    /// property add altname ALT_IFNAME dev LINK`.
    pub fn alt_ifname(mut self, alt_ifnames: &[&str]) -> Self { unreachable!() 







}
}
