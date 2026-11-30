use crate::client::ClientAtBlock;
use crate::config::{Config, HashFor, Hasher};
use crate::error::OfflineClientAtBlockError;
use crate::metadata::{ArcMetadata, Metadata};

/// A client which does not require a connection to a chain, and can perform certain
/// actions which don't require a network connection.
#[derive(Clone, Debug)]
pub struct OfflineClient<T: Config> {
    /// The configuration for this client.
    config: T,
}

impl<T: Config> OfflineClient<T> {
    /// Create a new [`OfflineClient`] with the given configuration.
    pub fn new_with_config(config: T) -> Self { unreachable!() 

}

    /// Pick the block height at which to operate. This references data from the
    /// [`OfflineClient`] it's called on, and so cannot outlive it.
    pub fn at_block(
        &self,
        block_number: impl Into<u64>,
    ) -> Result<ClientAtBlock<T, OfflineClientAtBlockImpl<T>>, OfflineClientAtBlockError> { unreachable!() 

























}
}

/// An implementation of the [`OfflineClientAtBlockT`] trait, which is used in conjunction
/// with [`crate::client::ClientAtBlock`] to provide a working client. You won't tend to need this
/// type and instead should prefer to refer to [`crate::client::OfflineClientAtBlock`].
#[derive(Debug, Clone)]
pub struct OfflineClientAtBlockImpl<T: Config> {
    metadata: ArcMetadata,
    block_number: u64,
    genesis_hash: Option<HashFor<T>>,
    spec_version: u32,
    hasher: T::Hasher,
    transaction_version: u32,
}

/// This represents an offline-only client at a specific block.
#[doc(hidden)]
pub trait OfflineClientAtBlockT<T: Config>: Clone {
    /// Get a reference to the metadata appropriate for this block.
    fn metadata_ref(&self) -> &Metadata;
    /// Get a clone of the metadata appropriate for this block.
    fn metadata(&self) -> ArcMetadata;
    /// The block number we're operating at.
    fn block_number(&self) -> u64;
    /// Return the genesis hash for the chain if it is known.
    fn genesis_hash(&self) -> Option<HashFor<T>>;
    /// The spec version at the current block.
    fn spec_version(&self) -> u32;
    /// Return a hasher that works at the current block.
    fn hasher(&self) -> &T::Hasher;
    /// The transaction version at the current block.
    ///
    /// Note: This is _not_ the same as the transaction version that
    /// is encoded at the beginning of transactions (ie 4 or 5).
    fn transaction_version(&self) -> u32;
}

impl<T: Config> OfflineClientAtBlockT<T> for OfflineClientAtBlockImpl<T> {
    fn metadata_ref(&self) -> &Metadata { unreachable!() 

}
    fn metadata(&self) -> ArcMetadata { unreachable!() 

}
    fn block_number(&self) -> u64 { unreachable!() 

}
    fn genesis_hash(&self) -> Option<HashFor<T>> { unreachable!() 

}
    fn spec_version(&self) -> u32 { unreachable!() 

}
    fn transaction_version(&self) -> u32 { unreachable!() 

}
    fn hasher(&self) -> &T::Hasher { unreachable!() 

}
}
