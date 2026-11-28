// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Polkadot.

// Polkadot is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Polkadot is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Polkadot.  If not, see <http://www.gnu.org/licenses/>.

//! Storage migrations for the dmp pallet.
//!
//! [`MigrateV0ToV1`] translates the old `Vec`-per-para layout
//! ([`v0::DownwardMessageQueues`]) into the paged layout
//! ([`DownwardMessageQueueMeta`] + [`DownwardMessageQueuePages`]).

use super::{inbound_downward_queue::InboundDownwardQueue, *};
#[cfg(feature = "try-runtime")]
use alloc::collections::btree_map::BTreeMap;
use alloc::vec::Vec;
use codec::{Decode, Encode, MaxEncodedLen};
use frame_support::{
	migrations::{MigrationId, SteppedMigration, SteppedMigrationError},
	pallet_prelude::ValueQuery,
	storage_alias,
	weights::WeightMeter,
	Twox64Concat,
};
use scale_info::TypeInfo;

/// Resume position for [`MigrateV0ToV1`]. Returning `Ok(None)` ends the migration; while
/// `v0::DownwardMessageQueues` has data, return `Some(_)`.
#[derive(Encode, Decode, MaxEncodedLen, TypeInfo, PartialEq, Eq, Clone, Debug)]
pub enum MigrationCursor {
	/// Resume by taking the next entry from `v0::DownwardMessageQueues::iter()`.
	Iterate,
	/// Resume mid-para: progress is encoded in the v0 entry itself (the unmigrated suffix
	/// has been written back into `v0::DownwardMessageQueues[para]`).
	InProgress { para: ParaId },
}

/// The in-code storage version.
pub const STORAGE_VERSION: StorageVersion = StorageVersion::new(1);

/// Identifier for migrations of this pallet.
const PALLET_MIGRATIONS_ID: &[u8; 21] = b"cumulus-dmp-queue-mbm";

/// The OLD (pre-paged) storage layout.
pub mod v0 {
	use super::*;

	#[storage_alias]
	pub type DownwardMessageQueues<T: Config> = StorageMap<
		crate::dmp::Pallet<T>,
		Twox64Concat,
		ParaId,
		Vec<InboundDownwardMessage<BlockNumberFor<T>>>,
		ValueQuery,
	>;
}

/// Migrate `v0::DownwardMessageQueues` into the paged layout.
pub struct MigrateV0ToV1<T>(core::marker::PhantomData<T>);

impl<T: Config> SteppedMigration for MigrateV0ToV1<T> {
	type Cursor = MigrationCursor;
	type Identifier = MigrationId<21>;

	fn id() -> Self::Identifier { unreachable!() 

}

	fn step(
		mut cursor: Option<Self::Cursor>,
		meter: &mut WeightMeter,
	) -> Result<Option<Self::Cursor>, SteppedMigrationError> { unreachable!() 

































































}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> { unreachable!() 





}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(_prev: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> { unreachable!() 







}
}
