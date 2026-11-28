use serde::{Deserialize, Serialize};

/// Well-known params for testnet
pub const TESTNET_MAGIC: u64 = 1097911063;
pub const TESTNET_NETWORK_ID: u64 = 0;

/// Well-known params for mainnet
pub const MAINNET_MAGIC: u64 = 764824073;
pub const MAINNET_NETWORK_ID: u64 = 1;

/// Well-known params for preview
pub const PREVIEW_MAGIC: u64 = 2;
pub const PREVIEW_NETWORK_ID: u64 = 0;

/// Well-known params for pre-production
pub const PRE_PRODUCTION_MAGIC: u64 = 1;
pub const PRE_PRODUCTION_NETWORK_ID: u64 = 0;

/// Well-known information about specific networks
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GenesisValues {
    pub magic: u64,
    pub network_id: u64,
    pub byron_epoch_length: u32,
    pub byron_slot_length: u32,
    pub byron_known_slot: u64,
    pub byron_known_hash: String,
    pub byron_known_time: u64,
    pub shelley_epoch_length: u32,
    pub shelley_slot_length: u32,
    pub shelley_known_slot: u64,
    pub shelley_known_hash: String,
    pub shelley_known_time: u64,
}

impl GenesisValues {
    /// Hardcoded values for mainnet
    pub fn mainnet() -> Self { unreachable!() 
















}

    /// Hardcoded values for testnet
    pub fn testnet() -> Self { unreachable!() 
















}

    pub fn preview() -> Self { unreachable!() 















}

    /// Hardcoded values for the "pre-prod" testnet
    pub fn preprod() -> Self { unreachable!() 
















}

    /// Uses the value of the magic to return either mainnet or testnet
    /// hardcoded values.
    pub fn from_magic(magic: u64) -> Option<GenesisValues> { unreachable!() 







}
}

impl Default for GenesisValues {
    fn default() -> Self { unreachable!() 

}
}
