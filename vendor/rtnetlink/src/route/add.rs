// SPDX-License-Identifier: MIT

use std::{marker::PhantomData, net::IpAddr};

use futures_util::stream::StreamExt;
use netlink_packet_core::{
    NetlinkMessage, NLM_F_ACK, NLM_F_CREATE, NLM_F_EXCL, NLM_F_REPLACE,
    NLM_F_REQUEST,
};
use netlink_packet_route::{route::RouteMessage, RouteNetlinkMessage};

use crate::{try_nl, Error, Handle};

/// A request to create a new route. This is equivalent to the `ip route add`
/// commands.
#[derive(Debug, Clone)]
pub struct RouteAddRequest<T = IpAddr> {
    handle: Handle,
    message: RouteMessage,
    replace: bool,
    _phantom: PhantomData<T>,
}

impl<T> RouteAddRequest<T> {
    pub(crate) fn new(handle: Handle, message: RouteMessage) -> Self { unreachable!() 






}

    pub fn message_mut(&mut self) -> &mut RouteMessage { unreachable!() 

}

    /// Replace existing matching route.
    pub fn replace(self) -> Self { unreachable!() 




}

    /// Execute the request.
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 
















}
}
