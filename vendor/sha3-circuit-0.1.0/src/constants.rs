//! Various constants used in the keccak specs

pub(crate) const KECCAK_BYTES_PER_LANE: usize = 8;

/// The size of a Keccak lane
pub(crate) const KECCAK_LANE_SIZE: usize = 64;

/// The width of Keccak state
pub(crate) const KECCAK_WIDTH: usize = 5;

/// The number of lanes of a Keccak state
pub(crate) const KECCAK_NUM_LANES: usize = KECCAK_WIDTH * KECCAK_WIDTH;

/// The number of rounds of Keccak
pub(crate) const KECCAK_NUM_ROUNDS: usize = 24;

/// The number of lanes absorbed before a Keccak-f application
pub(crate) const KECCAK_ABSORB_LANES: usize = 17;

/// The number of absorbed bytes per round
pub(crate) const KECCAK_ABSORB_BYTES: usize = KECCAK_ABSORB_LANES * KECCAK_BYTES_PER_LANE;

/// The number of squeezed bytes
pub const KECCAK_SQUEEZE_BYTES: usize = 32;





































