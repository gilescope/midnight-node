// SPDX-License-Identifier: MIT

use crate::{
    link::LinkMessageBuilder,
    packet_route::link::{InfoData, InfoKind, InfoMacVlan, MacVlanMode},
};

/// Represent MAC VLAN interface.
/// Example code on creating a MAC VLAN interface
/// ```no_run
/// use rtnetlink::{new_connection, packet_route::link::MacVlanMode,
///                 LinkMacVlan};
///
/// #[tokio::main]
/// async fn main() -> Result<(), String> {
///     let (connection, handle, _) = new_connection().unwrap();
///     tokio::spawn(connection);
///
///     handle
///         .link()
///         .add(
///             LinkMacVlan::new("macvlan100", 10, MacVlanMode::Bridge)
///                 .up()
///                 .build(),
///         )
///         .execute()
///         .await
///         .map_err(|e| format!("{e}"))
/// }
/// ```
///
/// Please check LinkMessageBuilder::<LinkMacVlan> for more detail.
#[derive(Debug)]
pub struct LinkMacVlan;

impl LinkMacVlan {
    /// Wrapper of `LinkMessageBuilder::<LinkMacVlan>::new().link().mode()`
    pub fn new(
        name: &str,
        base_iface_index: u32,
        mode: MacVlanMode,
    ) -> LinkMessageBuilder<Self> { unreachable!() 



}
}

impl LinkMessageBuilder<LinkMacVlan> {
    /// Create [LinkMessageBuilder] for MAC VLAN
    pub fn new(name: &str) -> Self { unreachable!() 


}

    pub fn append_info_data(mut self, info: InfoMacVlan) -> Self { unreachable!() 







}

    pub fn mode(self, mode: MacVlanMode) -> Self { unreachable!() 

}
}
