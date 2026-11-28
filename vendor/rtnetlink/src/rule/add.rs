// SPDX-License-Identifier: MIT

use std::{
    marker::PhantomData,
    net::{Ipv4Addr, Ipv6Addr},
};

use futures_util::stream::StreamExt;
use netlink_packet_core::{
    NetlinkMessage, NLM_F_ACK, NLM_F_CREATE, NLM_F_EXCL, NLM_F_REPLACE,
    NLM_F_REQUEST,
};
use netlink_packet_route::{
    route::RouteHeader,
    rule::{RuleAction, RuleAttribute, RuleMessage},
    AddressFamily, RouteNetlinkMessage,
};

use crate::{try_nl, Error, Handle};

/// A request to create a new rule. This is equivalent to the `ip rule add`
/// command.
#[derive(Debug, Clone)]
pub struct RuleAddRequest<T = ()> {
    handle: Handle,
    message: RuleMessage,
    replace: bool,
    _phantom: PhantomData<T>,
}

impl<T> RuleAddRequest<T> {
    pub(crate) fn new(handle: Handle) -> Self { unreachable!() 











}

    /// Sets the input interface name.
    pub fn input_interface(mut self, ifname: String) -> Self { unreachable!() 


}

    /// Sets the output interface name.
    pub fn output_interface(mut self, ifname: String) -> Self { unreachable!() 


}

    /// Sets the rule table.
    ///
    /// Default is main rule table.
    #[deprecated(note = "Please use `table_id` instead")]
    pub fn table(mut self, table: u8) -> Self { unreachable!() 


}

    /// Sets the rule table ID.
    ///
    /// Default is main rule table.
    pub fn table_id(mut self, table: u32) -> Self { unreachable!() 






}

    /// Set the tos.
    pub fn tos(mut self, tos: u8) -> Self { unreachable!() 


}

    /// Set action.
    pub fn action(mut self, action: RuleAction) -> Self { unreachable!() 


}

    /// Set the priority.
    pub fn priority(mut self, priority: u32) -> Self { unreachable!() 




}

    /// Set the fwmark
    pub fn fw_mark(mut self, fw_mark: u32) -> Self { unreachable!() 


}

    /// Build an IP v4 rule
    pub fn v4(mut self) -> RuleAddRequest<Ipv4Addr> { unreachable!() 







}

    /// Build an IP v6 rule
    pub fn v6(mut self) -> RuleAddRequest<Ipv6Addr> { unreachable!() 







}

    /// Replace existing matching rule.
    pub fn replace(self) -> Self { unreachable!() 




}

    /// Execute the request.
    pub async fn execute(self) -> Result<(), Error> { unreachable!() 

















}

    pub fn message_mut(&mut self) -> &mut RuleMessage { unreachable!() 

}
}

impl RuleAddRequest<Ipv4Addr> {
    /// Sets the source address prefix.
    pub fn source_prefix(mut self, addr: Ipv4Addr, prefix_length: u8) -> Self { unreachable!() 





}

    /// Sets the destination address prefix.
    pub fn destination_prefix(
        mut self,
        addr: Ipv4Addr,
        prefix_length: u8,
    ) -> Self { unreachable!() 





}
}

impl RuleAddRequest<Ipv6Addr> {
    /// Sets the source address prefix.
    pub fn source_prefix(mut self, addr: Ipv6Addr, prefix_length: u8) -> Self { unreachable!() 





}

    /// Sets the destination address prefix.
    pub fn destination_prefix(
        mut self,
        addr: Ipv6Addr,
        prefix_length: u8,
    ) -> Self { unreachable!() 





}
}
