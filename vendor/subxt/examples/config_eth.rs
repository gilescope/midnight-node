//! Configuring Subxt to talk to AssetHub.
use subxt::Error;
use subxt::config::{Config, DefaultTransactionExtensions, SubstrateConfig};

/// Our EthConfig wraps SubstrateConfig and configures the
/// account ID / address / signature to be based on 20 byte IDs.
#[derive(Debug, Clone, Default)]
pub struct EthConfig(SubstrateConfig);

impl Config for EthConfig {
    // Eth based chains use 20 byte account IDs
    // and ecdsa based signing:
    type Address = subxt::utils::eth::AccountId20;
    type AccountId = subxt::utils::eth::AccountId20;
    type Signature = subxt::utils::eth::Signature;

    // Just copy the default SubstrateConfig for these:
    type AssetId = <SubstrateConfig as Config>::AssetId;
    type Hasher = <SubstrateConfig as Config>::Hasher;
    type Header = <SubstrateConfig as Config>::Header;
    type TransactionExtensions = DefaultTransactionExtensions<EthConfig>;

    // Forward these methods to the default SubstrateConfig:
    fn genesis_hash(&self) -> Option<subxt::config::HashFor<Self>> { unreachable!() 

}
    fn legacy_types_for_spec_version<'this>(
        &'this self,
        spec_version: u32,
    ) -> Option<scale_info_legacy::TypeRegistrySet<'this>> { unreachable!() 

}
    fn metadata_for_spec_version(&self, spec_version: u32) -> Option<subxt::ArcMetadata> { unreachable!() 

}
    fn set_metadata_for_spec_version(&self, spec_version: u32, metadata: subxt::ArcMetadata) { unreachable!() 

}
    fn spec_and_transaction_version_for_block_number(
        &self,
        block_number: u64,
    ) -> Option<(u32, u32)> { unreachable!() 


}
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    // With the eth config defined, we can create a Subxt client using it:
    let _client = subxt::OnlineClient::<EthConfig>::new().await?;

    Ok(())
}
