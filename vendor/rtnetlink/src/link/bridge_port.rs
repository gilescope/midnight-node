// SPDX-License-Identifier: MIT

use crate::{
    packet_route::link::{
        BridgeMulticastRouterType, BridgePortState, InfoBridgePort,
        InfoPortData, InfoPortKind,
    },
    LinkMessageBuilder,
};

#[derive(Debug)]
pub struct LinkBridgePort;

impl LinkBridgePort {
    pub fn new(port_index: u32) -> LinkMessageBuilder<Self> { unreachable!() 



}
}

impl LinkMessageBuilder<LinkBridgePort> {
    /// Append arbitrary [InfoBridgePort]
    pub fn append_info_data(self, info: InfoBridgePort) -> Self { unreachable!() 










}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave fdb_flush`.
    pub fn fdb_flush(self) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave state STATE`.
    pub fn state(self, v: BridgePortState) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave priority PRIO`.
    pub fn priority(self, v: u16) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave cost COST`.
    pub fn cost(self, v: u32) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave guard { on | off }`.
    pub fn guard(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave hairpin { on | off }`.
    pub fn hairpin(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave root_block { on | off }`.
    pub fn root_block(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave learning { on | off }`.
    pub fn learning(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave flood { on | off }`.
    pub fn flood(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave proxy_arp { on | off }`.
    pub fn proxy_arp(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave proxy_arp_wifi { on | off }`.
    pub fn proxy_arp_wifi(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave mcast_router MULTICAST_ROUTER`.
    pub fn mcast_router(self, v: BridgeMulticastRouterType) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave mcast_fast_leave { on | off }`.
    /// and
    /// `ip link set name NAME type bridge_slave fastleave { on | off }`.
    pub fn mcast_fast_leave(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave bcast_flood { on | off }`.
    pub fn bcast_flood(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave mcast_flood { on | off }`.
    pub fn mcast_flood(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave mcast_to_unicast { on | off }`.
    pub fn mcast_to_unicast(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave group_fwd_mask MASK`.
    pub fn group_fwd_mask(self, v: u16) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave neigh_suppress { on | off }`.
    pub fn neigh_suppress(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave \
    ///     neigh_vlan_suppress { on | off }`.
    pub fn neigh_vlan_suppress(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave vlan_tunnel { on | off }`.
    pub fn vlan_tunnel(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave isolated { on | off }`.
    pub fn isolated(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave locked { on | off }`.
    pub fn locked(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave mab { on | off }`.
    pub fn mab(self, v: bool) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave backup_port DEVICE`
    /// but only accept interface index. Setting to 0 equal to
    /// `Self::nobackup_port()`.
    pub fn backup_port(self, iface_index: u32) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave nobackup_port`
    pub fn nobackup_port(self) -> Self { unreachable!() 

}

    /// This is equivalent to
    /// `ip link set name NAME type bridge_slave backup_nhid NHID`
    pub fn backup_nhid(self, v: u32) -> Self { unreachable!() 

}
}
