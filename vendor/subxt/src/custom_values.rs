//! This module exposes [`CustomValuesClient`], which has methods for working with custom values.
//! It's created by calling [`crate::client::ClientAtBlock::custom_values()`].

mod address;

use crate::client::OfflineClientAtBlockT;
use crate::config::Config;
use crate::error::CustomValueError;
use crate::utils::Maybe;
use derive_where::derive_where;
use frame_decode::custom_values::CustomValueTypeInfo;
use scale_decode::IntoVisitor;

pub use address::{Address, DynamicAddress, StaticAddress, dynamic};

/// A client for working with custom values. See [the module docs](crate::custom_values) for more.
#[derive_where(Clone; Client)]
pub struct CustomValuesClient<'atblock, T, Client> {
    client: &'atblock Client,
    marker: std::marker::PhantomData<T>,
}

impl<'atblock, T, Client> CustomValuesClient<'atblock, T, Client> {
    /// Create a new [`CustomValuesClient`].
    pub(crate) fn new(client: &'atblock Client) -> Self { unreachable!() 




}
}

impl<'atblock, T: Config, Client: OfflineClientAtBlockT<T>>
    CustomValuesClient<'atblock, T, Client>
{
    /// Run the validation logic against some custom value address you'd like to access. Returns `Ok(())`
    /// if the address is valid (or if it's not possible to check since the address has no validation hash).
    /// Returns an error if the address was not valid (wrong name, type or raw bytes)
    pub fn validate<Addr: Address>(&self, address: Addr) -> Result<(), CustomValueError> { unreachable!() 












}

    /// Access a custom value by the address it is registered under. This can be just a [str] to get back a dynamic value,
    /// or a static address from the generated static interface to get a value of a static type returned.
    pub fn entry<Addr: Address<IsDecodable = Maybe>>(
        &self,
        address: Addr,
    ) -> Result<Addr::Target, CustomValueError> { unreachable!() 














}

    /// Access the bytes of a custom value by the address it is registered under.
    pub fn entry_bytes<Addr: Address>(&self, address: Addr) -> Result<Vec<u8>, CustomValueError> { unreachable!() 










}
}
