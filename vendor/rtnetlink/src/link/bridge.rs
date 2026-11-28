// SPDX-License-Identifier: MIT

use crate::{
    link::LinkMessageBuilder,
    packet_route::link::{
        BridgeBooleanOptionFlags, BridgeBooleanOptions,
        BridgeMulticastRouterType, BridgeStpState, InfoBridge, InfoData,
        InfoKind, VlanProtocol,
    },
};

/// Represent Linux Bridge interface.
/// Example code on creating a linux bridge interface
/// ```no_run
/// use rtnetlink::{new_connection, LinkBridge};
/// #[tokio::main]
/// async fn main() -> Result<(), String> {
///     let (connection, handle, _) = new_connection().unwrap();
///     tokio::spawn(connection);
///
///     handle
///         .link()
///         .add(LinkBridge::new("br0").build())
///         .execute()
///         .await
///         .map_err(|e| format!("{e}"))
/// }
/// ```
///
/// Please check LinkMessageBuilder::<LinkBridge> for more detail.
#[derive(Debug)]
pub struct LinkBridge;

impl LinkBridge {
    /// Equal to `LinkMessageBuilder::<LinkBridge>::new().up()`
    pub fn new(name: &str) -> LinkMessageBuilder<Self> { unreachable!() 

}
}

impl LinkMessageBuilder<LinkBridge> {
    /// Create [LinkMessageBuilder] for linux bridge
    pub fn new(name: &str) -> Self { unreachable!() 


}

    pub fn append_info_data(self, info: InfoBridge) -> Self { unreachable!() 








}

    pub fn set_boolean_opt(
        self,
        opt: BridgeBooleanOptionFlags,
        value: bool,
    ) -> Self { unreachable!() 


























}

    pub fn ageing_time(self, value: u32) -> Self { unreachable!() 

}

    pub fn group_fwd_mask(self, value: u16) -> Self { unreachable!() 

}

    pub fn group_address(self, value: [u8; 6]) -> Self { unreachable!() 

}

    pub fn forward_delay(self, value: u32) -> Self { unreachable!() 

}

    pub fn hello_time(self, value: u32) -> Self { unreachable!() 

}

    pub fn max_age(self, value: u32) -> Self { unreachable!() 

}

    pub fn stp_state(self, value: BridgeStpState) -> Self { unreachable!() 

}

    pub fn mst_enabled(self, value: bool) -> Self { unreachable!() 

}

    pub fn priority(self, value: u16) -> Self { unreachable!() 

}

    pub fn no_linklocal_learn(self, value: bool) -> Self { unreachable!() 

}

    pub fn fdb_local_vlan_0(self, value: bool) -> Self { unreachable!() 

}

    pub fn fdb_max_learned(self, value: u32) -> Self { unreachable!() 

}

    pub fn vlan_filtering(self, value: bool) -> Self { unreachable!() 

}

    pub fn vlan_protocol(self, value: VlanProtocol) -> Self { unreachable!() 

}

    pub fn vlan_default_pvid(self, value: u16) -> Self { unreachable!() 

}

    pub fn vlan_stats_enabled(self, value: bool) -> Self { unreachable!() 

}

    pub fn vlan_stats_per_port(self, value: bool) -> Self { unreachable!() 

}

    pub fn mcast_snooping(self, value: bool) -> Self { unreachable!() 

}

    pub fn mcast_vlan_snooping(self, value: bool) -> Self { unreachable!() 




}

    pub fn mcast_router(self, value: BridgeMulticastRouterType) -> Self { unreachable!() 

}

    pub fn mcast_query_use_ifaddr(self, value: bool) -> Self { unreachable!() 

}

    pub fn mcast_querier(self, value: bool) -> Self { unreachable!() 

}

    pub fn mcast_hash_max(self, value: u32) -> Self { unreachable!() 

}

    pub fn mcast_last_member_count(self, value: u32) -> Self { unreachable!() 

}

    pub fn mcast_startup_query_count(self, value: u32) -> Self { unreachable!() 

}

    pub fn mcast_last_member_interval(self, value: u64) -> Self { unreachable!() 

}

    pub fn mcast_membership_interval(self, value: u64) -> Self { unreachable!() 

}

    pub fn mcast_querier_interval(self, value: u64) -> Self { unreachable!() 

}

    pub fn mcast_query_interval(self, value: u64) -> Self { unreachable!() 

}

    pub fn mcast_query_response_interval(self, value: u64) -> Self { unreachable!() 

}

    pub fn mcast_startup_query_interval(self, value: u64) -> Self { unreachable!() 

}

    pub fn mcast_stats_enabled(self, value: bool) -> Self { unreachable!() 

}

    pub fn mcast_igmp_version(self, value: u8) -> Self { unreachable!() 

}

    pub fn mcast_mld_version(self, value: u8) -> Self { unreachable!() 

}

    pub fn nf_call_iptables(self, value: bool) -> Self { unreachable!() 

}

    pub fn nf_call_ip6tables(self, value: bool) -> Self { unreachable!() 

}

    pub fn nf_call_arptables(self, value: bool) -> Self { unreachable!() 

}

    pub fn mdb_offload_fail_notification(self, value: bool) -> Self { unreachable!() 




}
}
