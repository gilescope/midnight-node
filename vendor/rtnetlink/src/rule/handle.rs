// SPDX-License-Identifier: MIT

use netlink_packet_route::rule::RuleMessage;

use crate::{
    Handle, IpVersion, RuleAddRequest, RuleDelRequest, RuleGetRequest,
};

#[derive(Debug, Clone)]
pub struct RuleHandle(Handle);

impl RuleHandle {
    pub fn new(handle: Handle) -> Self { unreachable!() 

}

    /// Retrieve the list of route rule entries (equivalent to `ip rule show`)
    pub fn get(&self, ip_version: IpVersion) -> RuleGetRequest { unreachable!() 

}

    /// Add a route rule entry (equivalent to `ip rule add`)
    pub fn add(&self) -> RuleAddRequest { unreachable!() 

}

    /// Delete the given route rule entry (equivalent to `ip rule del`)
    pub fn del(&self, rule: RuleMessage) -> RuleDelRequest { unreachable!() 

}
}
