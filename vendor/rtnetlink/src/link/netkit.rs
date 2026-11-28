// SPDX-License-Identifier: MIT

use crate::{
    packet_route::link::{
        InfoData, InfoKind, InfoNetkit, NetkitMode, NetkitPolicy, NetkitScrub,
    },
    LinkMessageBuilder, LinkUnspec,
};

#[derive(Debug)]
/// Represent netkit virtual interface.
/// Netkit devices are used for container networking and BPF programs.
///
/// Example code on creating a netkit pair:
/// ```no_run
/// use rtnetlink::{new_connection, LinkNetkit, packet_route::link::NetkitMode};
/// #[tokio::main]
/// async fn main() -> Result<(), String> {
///     let (connection, handle, _) = new_connection().unwrap();
///     tokio::spawn(connection);
///
///     handle
///         .link()
///         .add(LinkNetkit::new("netkit0", "netkit0-peer", NetkitMode::L3).build())
///         .execute()
///         .await
///         .map_err(|e| format!("{e}"))
/// }
/// ```
///
/// Please check LinkMessageBuilder::<LinkNetkit> for more detail.
pub struct LinkNetkit;

impl LinkNetkit {
    /// Equal to `LinkMessageBuilder::<LinkNetkit>::new(name, peer, mode)`
    pub fn new(
        name: &str,
        peer: &str,
        mode: NetkitMode,
    ) -> LinkMessageBuilder<Self> { unreachable!() 

}
}

impl LinkMessageBuilder<LinkNetkit> {
    /// Create [LinkMessageBuilder] for netkit
    pub fn new(name: &str, peer: &str, mode: NetkitMode) -> Self { unreachable!() 




}

    /// Set the peer interface name
    pub fn peer(self, peer: &str) -> Self { unreachable!() 





}

    /// Set the netkit mode (L2 or L3)
    pub fn mode(self, mode: NetkitMode) -> Self { unreachable!() 

}

    /// Set the primary interface flag
    pub fn primary(self, primary: bool) -> Self { unreachable!() 

}

    /// Set the policy for the primary interface
    pub fn policy(self, policy: NetkitPolicy) -> Self { unreachable!() 

}

    /// Set the policy for the peer interface
    pub fn peer_policy(self, policy: NetkitPolicy) -> Self { unreachable!() 

}

    /// Set the scrub settings for the primary interface
    pub fn scrub(self, scrub: NetkitScrub) -> Self { unreachable!() 

}

    /// Set the scrub settings for the peer interface
    pub fn peer_scrub(self, scrub: NetkitScrub) -> Self { unreachable!() 

}

    /// Set the desired headroom
    pub fn headroom(self, headroom: u16) -> Self { unreachable!() 

}

    /// Set the desired tailroom
    pub fn tailroom(self, tailroom: u16) -> Self { unreachable!() 

}

    /// Helper to append netkit-specific info data
    fn append_info_data(mut self, info: InfoNetkit) -> Self { unreachable!() 







}
}
