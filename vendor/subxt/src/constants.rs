//! This module exposes [`ConstantsClient`], which has methods for working with constants. It's
//! created by calling [`crate::client::ClientAtBlock::constants()`].

mod address;

use crate::client::OfflineClientAtBlockT;
use crate::config::Config;
use crate::error::ConstantError;
use frame_decode::constants::ConstantTypeInfo;
use scale_decode::IntoVisitor;
use std::marker::PhantomData;

pub use address::{Address, DynamicAddress, StaticAddress, dynamic};

/// A client for working with constants. See [the module docs](crate::constants) for more.
#[derive(Clone)]
pub struct ConstantsClient<'atblock, T, Client> {
    client: &'atblock Client,
    marker: PhantomData<T>,
}

impl<'atblock, T, Client> ConstantsClient<'atblock, T, Client> {
    pub(crate) fn new(client: &'atblock Client) -> Self { unreachable!() 




}
}

impl<'atblock, T: Config, Client: OfflineClientAtBlockT<T>> ConstantsClient<'atblock, T, Client> {
    /// Run the validation logic against some constant address you'd like to access. Returns `Ok(())`
    /// if the address is valid (or if it's not possible to check since the address has no validation hash).
    /// Return an error if the address was not valid or something went wrong trying to validate it (ie
    /// the pallet or constant in question do not exist at all).
    pub fn validate<Addr: Address>(&self, address: Addr) -> Result<(), ConstantError> { unreachable!() 

















}

    /// Access the constant at the given address, returning the value defined by this address.
    pub fn entry<Addr: Address>(&self, address: Addr) -> Result<Addr::Target, ConstantError> { unreachable!() 
















}

    /// Access the bytes of a constant by its address.
    pub fn entry_bytes<Addr: Address>(&self, address: Addr) -> Result<Vec<u8>, ConstantError> { unreachable!() 










}
}
