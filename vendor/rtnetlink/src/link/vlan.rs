// SPDX-License-Identifier: MIT

use crate::{
    packet_route::link::{
        InfoData, InfoKind, InfoVlan, VlanFlags, VlanProtocol, VlanQosMapping,
    },
    LinkMessageBuilder,
};

/// A quality-of-service mapping between the internal priority `from` to the
/// external vlan priority `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QosMapping {
    pub from: u32,
    pub to: u32,
}

impl From<QosMapping> for VlanQosMapping {
    fn from(QosMapping { from, to }: QosMapping) -> Self { unreachable!() 

}
}

/// Represent VLAN interface.
/// Example code on creating a VLAN interface
/// ```no_run
/// use rtnetlink::{new_connection, LinkVlan};
/// #[tokio::main]
/// async fn main() -> Result<(), String> {
///     let (connection, handle, _) = new_connection().unwrap();
///     tokio::spawn(connection);
///
///     handle
///         .link()
///         .add(
///             LinkVlan::new("vlan100", 10, 100)
///                 .up()
///                 .build()
///         )
///         .execute()
///         .await
///         .map_err(|e| format!("{e}"))
/// }
/// ```
///
/// Please check LinkMessageBuilder::<LinkVlan> for more detail.
#[derive(Debug)]
pub struct LinkVlan;

impl LinkVlan {
    /// Wrapper of `LinkMessageBuilder::<LinkVlan>::new().id().dev()`
    pub fn new(
        name: &str,
        base_iface_index: u32,
        vlan_id: u16,
    ) -> LinkMessageBuilder<Self> { unreachable!() 



}
}

impl LinkMessageBuilder<LinkVlan> {
    /// Create [LinkMessageBuilder] for VLAN
    pub fn new(name: &str) -> Self { unreachable!() 


}

    pub fn append_info_data(mut self, info: InfoVlan) -> Self { unreachable!() 







}

    /// VLAN ID
    pub fn id(self, vlan_id: u16) -> Self { unreachable!() 

}

    /// VLAN protocol
    pub fn protocol(self, protocol: VlanProtocol) -> Self { unreachable!() 

}

    /// VLAN flags
    pub fn flags(self, flags: VlanFlags, mask: VlanFlags) -> Self { unreachable!() 

}

    /// ingress QoS and egress QoS
    pub fn qos<I, E>(self, ingress_qos: I, egress_qos: E) -> Self
    where
        I: IntoIterator<Item = QosMapping>,
        E: IntoIterator<Item = QosMapping>,
    { unreachable!() 














}
}
