// SPDX-License-Identifier: MIT

use super::{
    LinkAddRequest, LinkDelPropRequest, LinkDelRequest, LinkGetRequest,
    LinkNewPropRequest, LinkSetRequest,
};
use crate::{
    packet_core::{NLM_F_ACK, NLM_F_REQUEST},
    packet_route::link::LinkMessage,
    Handle,
};

pub struct LinkHandle(Handle);

impl LinkHandle {
    pub fn new(handle: Handle) -> Self { unreachable!() 

}

    /// Using `RTM_SETLINK`. Currently this is only used for bridge commands
    /// like `bridge vlan` and `bridge vlan`.
    /// For changing existing network interface, please use
    /// [LinkHandle::add()]
    pub fn set(&self, message: LinkMessage) -> LinkSetRequest { unreachable!() 

}

    pub fn add(&self, message: LinkMessage) -> LinkAddRequest { unreachable!() 

}

    /// Equal to `ip link set` command.
    pub fn change(&self, message: LinkMessage) -> LinkAddRequest { unreachable!() 


}

    pub fn property_add(&self, index: u32) -> LinkNewPropRequest { unreachable!() 

}

    pub fn property_del(&self, index: u32) -> LinkDelPropRequest { unreachable!() 

}

    pub fn del(&self, index: u32) -> LinkDelRequest { unreachable!() 

}

    /// Delete specified information from interface.
    /// For example: To delete bridge VLANs, it is required to include
    /// LinkMessage of VLAN information to delete.
    pub fn del_with_message(&self, message: LinkMessage) -> LinkDelRequest { unreachable!() 

}

    /// Retrieve the list of links (equivalent to `ip link show`)
    pub fn get(&self) -> LinkGetRequest { unreachable!() 

}

    /// The `LinkHandle::set()` cannot be used for setting bond or bridge port
    /// configuration, `RTM_NEWLINK` and `NLM_F_REQUEST|NLM_F_ACK` are required,
    /// Equal to `LinkAddRequest::new().set_flags(NLM_F_REQUEST | NLM_F_ACK)`
    pub fn set_port(&self, message: LinkMessage) -> LinkAddRequest { unreachable!() 


}
}
