// SPDX-License-Identifier: MIT

use crate::{
    packet_route::{
        link::{
            AfSpecBridge, BridgeFlag, BridgeVlanInfo, BridgeVlanInfoFlags,
            LinkAttribute,
        },
        AddressFamily,
    },
    LinkMessageBuilder,
};

#[derive(Debug)]
pub struct LinkBridgeVlan;

impl LinkBridgeVlan {
    pub fn new(port_index: u32) -> LinkMessageBuilder<Self> { unreachable!() 



}
}

impl LinkMessageBuilder<LinkBridgeVlan> {
    /// Append arbitrary [LinkAttribute::AfSpecBridge]
    pub fn append_af_spec(self, spec: AfSpecBridge) -> Self { unreachable!() 










}

    pub fn vlan(self, vid: u16, flags: BridgeVlanInfoFlags) -> Self { unreachable!() 




}

    /// Helper function by adding [BridgeVlanInfoFlags::RangeBegin]
    /// automatically to `flags`
    pub fn vlan_range_start(
        self,
        vid: u16,
        flags: BridgeVlanInfoFlags,
    ) -> Self { unreachable!() 

}

    /// Helper function by adding [BridgeVlanInfoFlags::RangeEnd]
    /// automatically to `flags`
    pub fn vlan_range_end(self, vid: u16, flags: BridgeVlanInfoFlags) -> Self { unreachable!() 

}

    /// Change VLAN of bridge itself
    /// Equal to the `self` argument in `bridge vlan add dev br0 vid 11 self`
    pub fn bridge_self(self) -> Self { unreachable!() 

}
}
