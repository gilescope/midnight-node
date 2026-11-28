// SPDX-License-Identifier: MIT

use netlink_packet_core::DefaultNla;
use netlink_packet_route::link::{
    InfoMacSec, MacSecCipherId, MacSecOffload, MacSecValidate,
};

use crate::{
    link::LinkMessageBuilder,
    packet_route::link::{InfoData, InfoKind},
};

/// Represent MACsec interface.
/// Example code on creating a MACsec interface
/// ```no_run
/// use rtnetlink::{new_connection, LinkMacSec};
///
/// #[tokio::main]
/// async fn main() -> Result<(), String> {
///     let (connection, handle, _) = new_connection().unwrap();
///     tokio::spawn(connection);
///
///     handle
///         .link()
///         .add(
///             LinkMacSec::new("macsec0", 10)
///                 .up()
///                 .build(),
///         )
///         .execute()
///         .await
///         .map_err(|e| format!("{e}"))
/// }
/// ```
///
/// Please check LinkMessageBuilder::<LinkMacSec> for more detail.
#[derive(Debug)]
pub struct LinkMacSec;

impl LinkMacSec {
    /// Wrapper of `LinkMessageBuilder::<LinkMacSec>::new().link().mode()`
    pub fn new(name: &str, base_iface_index: u32) -> LinkMessageBuilder<Self> { unreachable!() 

}
}

impl LinkMessageBuilder<LinkMacSec> {
    /// Create [LinkMessageBuilder] for MACSEC
    pub fn new(name: &str) -> Self { unreachable!() 


}

    pub fn append_info_data(mut self, info: InfoMacSec) -> Self { unreachable!() 







}

    pub fn sci(self, sci: u64) -> Self { unreachable!() 

}

    pub fn port(self, port: u16) -> Self { unreachable!() 

}

    pub fn icv_len(self, icv_len: u8) -> Self { unreachable!() 

}

    pub fn cipher_suite(self, cipher_suite: MacSecCipherId) -> Self { unreachable!() 

}

    pub fn window(self, window: u32) -> Self { unreachable!() 

}

    pub fn encoding_sa(self, encoding_sa: u8) -> Self { unreachable!() 

}

    pub fn encrypt(self, encrypt: bool) -> Self { unreachable!() 

}

    pub fn protect(self, protect: bool) -> Self { unreachable!() 

}

    pub fn inc_sci(self, inc_sci: bool) -> Self { unreachable!() 

}

    pub fn es(self, es: bool) -> Self { unreachable!() 

}

    pub fn scb(self, scb: bool) -> Self { unreachable!() 

}

    pub fn replay_protect(self, replay_protect: bool) -> Self { unreachable!() 





}

    pub fn validation(self, validation: MacSecValidate) -> Self { unreachable!() 

}

    pub fn offload(self, offload: MacSecOffload) -> Self { unreachable!() 

}

    pub fn other(self, other: DefaultNla) -> Self { unreachable!() 

}
}
