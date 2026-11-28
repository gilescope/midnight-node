// SPDX-License-Identifier: MIT

use netlink_packet_route::route::RouteMessage;

use crate::{Handle, RouteAddRequest, RouteDelRequest, RouteGetRequest};

#[derive(Debug, Clone)]
pub struct RouteHandle(Handle);

impl RouteHandle {
    pub fn new(handle: Handle) -> Self { unreachable!() 

}

    /// Retrieve the list of routing table entries (equivalent to `ip route
    /// show`)
    /// The `RouteMessage` could be built by [crate::RouteMessageBuilder].
    /// In order to perform kernel side filter, please enable
    /// `NETLINK_GET_STRICT_CHK` via
    /// `rtnetlink::sys::Socket::set_netlink_get_strict_chk(true)`.
    pub fn get(&self, route: RouteMessage) -> RouteGetRequest { unreachable!() 

}

    /// Add an routing table entry (equivalent to `ip route add`)
    /// The `RouteMessage` could be built by [crate::RouteMessageBuilder].
    pub fn add(&self, route: RouteMessage) -> RouteAddRequest { unreachable!() 

}

    /// Delete the given routing table entry (equivalent to `ip route del`)
    /// The `RouteMessage` could be built by [crate::RouteMessageBuilder].
    pub fn del(&self, route: RouteMessage) -> RouteDelRequest { unreachable!() 

}
}
