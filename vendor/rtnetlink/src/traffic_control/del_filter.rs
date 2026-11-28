// SPDX-License-Identifier: MIT

use futures_util::stream::StreamExt;
use netlink_packet_core::{NetlinkMessage, NLM_F_ACK, NLM_F_REQUEST};
use netlink_packet_route::{
    tc::{TcHandle, TcMessage},
    RouteNetlinkMessage,
};

use crate::{try_nl, Error, Handle};

#[derive(Debug, Clone)]
pub struct TrafficFilterDelRequest {
    handle: Handle,
    message: TcMessage,
    flags: u16,
}

impl TrafficFilterDelRequest {
    pub(crate) fn new(handle: Handle, ifindex: i32) -> Self { unreachable!() 





}

    /// Execute the request
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 

















}

    /// Set parent.
    /// Equivalent to `[ root | ingress | egress | parent CLASSID ]`
    /// command args. They are mutually exclusive.
    pub fn parent(mut self, parent: u32) -> Self { unreachable!() 


}

    /// Set parent to root.
    pub fn root(mut self) -> Self { unreachable!() 


}

    /// Set parent to ingress.
    pub fn ingress(mut self) -> Self { unreachable!() 





}

    /// Set parent to egress.
    pub fn egress(mut self) -> Self { unreachable!() 





}
}
