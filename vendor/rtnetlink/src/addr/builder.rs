// SPDX-License-Identifier: MIT

use std::{
    marker::PhantomData,
    net::{Ipv4Addr, Ipv6Addr},
};

use netlink_packet_route::{
    address::{AddressAttribute, AddressMessage},
    AddressFamily,
};

#[derive(Debug)]
/// Helper struct for building [AddressMessage].
pub struct AddressMessageBuilder<T> {
    message: AddressMessage,
    _phantom: PhantomData<T>,
}

impl<T> AddressMessageBuilder<T> {
    /// Create a new [AddressMessageBuilder] without specifying the address
    /// family.
    fn new_no_address_family() -> Self { unreachable!() 




}

    /// Sets the interface index.
    pub fn index(mut self, index: u32) -> Self { unreachable!() 


}

    /// Builds [AddressMessage].
    pub fn build(self) -> AddressMessage { unreachable!() 

}
}

impl Default for AddressMessageBuilder<Ipv4Addr> {
    fn default() -> Self { unreachable!() 

}
}

impl AddressMessageBuilder<Ipv4Addr> {
    /// Create a new [AddressMessageBuilder] for IPv4 addresses.
    pub fn new() -> Self { unreachable!() 



}

    /// Sets the address and prefix length.
    pub fn address(mut self, address: Ipv4Addr, prefix_len: u8) -> Self { unreachable!() 






























}
}

impl Default for AddressMessageBuilder<Ipv6Addr> {
    fn default() -> Self { unreachable!() 

}
}

impl AddressMessageBuilder<Ipv6Addr> {
    /// Create a new [AddressMessageBuilder] for IPv6 addresses.
    pub fn new() -> Self { unreachable!() 



}

    /// Sets the address and prefix length.
    pub fn address(mut self, address: Ipv6Addr, prefix_len: u8) -> Self { unreachable!() 



















}
}
