// SPDX-License-Identifier: MIT

use crate::{
    link::LinkMessageBuilder,
    packet_route::link::{InfoData, InfoKind, InfoMacVtap, MacVtapMode},
};

/// Represent MAC VTAP interface.
/// Example code on creating a MAC VTAP interface
/// ```no_run
/// use rtnetlink::{new_connection, packet_route::link::MacVtapMode,
///                 LinkMacVtap};
///
/// #[tokio::main]
/// async fn main() -> Result<(), String> {
///     let (connection, handle, _) = new_connection().unwrap();
///     tokio::spawn(connection);
///
///     handle
///         .link()
///         .add(
///             LinkMacVtap::new("macvtap100", 10, MacVtapMode::Bridge)
///                 .up()
///                 .build(),
///         )
///         .execute()
///         .await
///         .map_err(|e| format!("{e}"))
/// }
/// ```
///
/// Please check LinkMessageBuilder::<LinkMacVtap> for more detail.
#[derive(Debug)]
pub struct LinkMacVtap;

impl LinkMacVtap {
    /// Wrapper of `LinkMessageBuilder::<LinkMacVtap>::new().link().mode()`
    pub fn new(
        name: &str,
        base_iface_index: u32,
        mode: MacVtapMode,
    ) -> LinkMessageBuilder<Self> { unreachable!() 



}
}

impl LinkMessageBuilder<LinkMacVtap> {
    /// Create [LinkMessageBuilder] for Mac VTAP interface
    pub fn new(name: &str) -> Self { unreachable!() 


}

    pub fn append_info_data(mut self, info: InfoMacVtap) -> Self { unreachable!() 







}

    pub fn mode(self, mode: MacVtapMode) -> Self { unreachable!() 

}
}
