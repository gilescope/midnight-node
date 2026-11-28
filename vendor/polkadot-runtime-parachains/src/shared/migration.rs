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

use super::*;
use frame_support::{
	pallet_prelude::ValueQuery, traits::UncheckedOnRuntimeUpgrade, weights::Weight,
};
use polkadot_primitives::vstaging::RelayParentInfo;

#[cfg(feature = "try-runtime")]
const LOG_TARGET: &str = "runtime::shared";

pub mod v1 {
	use super::*;
	use alloc::collections::vec_deque::VecDeque;
	use codec::{Decode, Encode};
	use frame_support::storage_alias;

	/// The old `AllowedRelayParents` storage at version 1 (a StorageValue).
	/// This occupied the storage key `twox128("ParasShared") ++ twox128("AllowedRelayParents")`.
	/// In v2, this storage name is reused as a StorageDoubleMap, so the old value must be removed.
	#[storage_alias]
	pub(crate) type AllowedRelayParents<T: Config> = StorageValue<
		Pallet<T>,
		AllowedRelayParentsTracker<<T as frame_system::Config>::Hash, BlockNumberFor<T>>,
		ValueQuery,
	>;

	/// The v1 relay parent info stored in the old tracker's buffer.
	#[derive(Encode, Decode, Default, TypeInfo, Debug)]
	pub struct RelayParentInfo<Hash> {
		pub relay_parent: Hash,
		pub state_root: Hash,
		pub claim_queue: BTreeMap<Id, BTreeMap<u8, BTreeSet<CoreIndex>>>,
	}

	/// The v1 allowed relay parents tracker (StorageValue format).
	#[derive(Encode, Decode, Default, TypeInfo)]
	pub struct AllowedRelayParentsTracker<Hash, BlockNumber> {
		pub buffer: VecDeque<RelayParentInfo<Hash>>,
		pub latest_number: BlockNumber,
	}

	impl<Hash: PartialEq, BlockNumber: AtLeast32BitUnsigned + Copy>
		AllowedRelayParentsTracker<Hash, BlockNumber>
	{
		pub(crate) fn hypothetical_earliest_block_number(
			&self,
			now: BlockNumber,
			max_ancestry_len: u32,
		) -> BlockNumber { unreachable!() 



}

		pub(crate) fn get_number(&self, relay_parent: Hash) -> Option<BlockNumber> { unreachable!() 





}
	}
}

mod v2 {
	use super::*;

	#[cfg(feature = "try-runtime")]
	use frame_support::{
		ensure,
		traits::{GetStorageVersion, StorageVersion},
	};

	pub struct VersionUncheckedMigrateToV2<T>(core::marker::PhantomData<T>);

	impl<T: Config> UncheckedOnRuntimeUpgrade for VersionUncheckedMigrateToV2<T> {
		#[cfg(feature = "try-runtime")]
		fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> { unreachable!() 











}

		fn on_runtime_upgrade() -> Weight { unreachable!() 
































































}

		#[cfg(feature = "try-runtime")]
		fn post_upgrade(state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> { unreachable!() 


















































}
	}
}

/// Migrate shared module storage from v1 to v2.
pub type MigrateToV2<T> = frame_support::migrations::VersionedMigration<
	1,
	2,
	v2::VersionUncheckedMigrateToV2<T>,
	Pallet<T>,
	<T as frame_system::Config>::DbWeight,
>;

#[cfg(test)]
mod tests {
	use super::{v1, v2::VersionUncheckedMigrateToV2, *};
	use crate::mock::{new_test_ext, MockGenesisConfig, Test};
	use frame_support::traits::UncheckedOnRuntimeUpgrade;
	use polkadot_primitives::Hash;

	#[test]
	fn migrate_v1_to_v2() {
		new_test_ext(MockGenesisConfig::default()).execute_with(|| {
			// Set up v1 state: populate the old AllowedRelayParents StorageValue.
			let old_tracker = v1::AllowedRelayParentsTracker {
				latest_number: 200u32,
				buffer: (0..10u32)
					.map(|idx| v1::RelayParentInfo {
						relay_parent: Hash::from_low_u64_ne(idx as u64),
						state_root: Hash::from_low_u64_ne(100 + idx as u64),
						claim_queue: [(Id::from(idx), BTreeMap::new())].into_iter().collect(),
					})
					.collect(),
			};
			v1::AllowedRelayParents::<Test>::put(old_tracker);

			// Set session index.
			let session_index = 5;
			CurrentSessionIndex::<Test>::set(session_index);

			// Run migration.
			<VersionUncheckedMigrateToV2<Test> as UncheckedOnRuntimeUpgrade>::on_runtime_upgrade();

			// Verify AllowedSchedulingParents was populated correctly.
			let new_tracker = AllowedSchedulingParents::<Test>::get();
			assert_eq!(new_tracker.buffer.len(), 10);
			assert_eq!(new_tracker.latest_number, 200u32);

			for idx in 0..10u32 {
				let expected_hash = Hash::from_low_u64_ne(idx as u64);
				assert_eq!(new_tracker.buffer[idx as usize].scheduling_parent, expected_hash);
				let expected_cq = [(Id::from(idx), BTreeMap::new())].into_iter().collect();
				assert_eq!(new_tracker.buffer[idx as usize].claim_queue, expected_cq);
			}

			// Verify old AllowedRelayParents StorageValue was removed.
			assert!(v1::AllowedRelayParents::<Test>::get().buffer.is_empty());

			// Verify OldestRelayParentSession was initialized.
			assert_eq!(OldestRelayParentSession::<Test>::get(), 5);

			// Verify AllowedRelayParents DoubleMap was populated with all entries
			// under the current session (5).
			assert_eq!(AllowedRelayParents::<Test>::iter_prefix(session_index).count(), 10);
			assert_eq!(AllowedRelayParents::<Test>::iter().count(), 10);

			for idx in 0..10u32 {
				let relay_parent = Hash::from_low_u64_ne(idx as u64);
				let expected_state_root = Hash::from_low_u64_ne(100 + idx as u64);

				let info = AllowedRelayParents::<Test>::get(session_index, relay_parent)
					.expect("relay parent should be in DoubleMap");
				assert_eq!(info.state_root, expected_state_root);
				assert_eq!(info.number, 200 - 10 + idx + 1);
			}

			// Verify the MinimumRelayParentNumber was set correctly.
			assert_eq!(MinimumRelayParentNumber::<Test>::get(session_index).unwrap(), 191);
		});
	}

	#[test]
	fn migrate_v1_to_v2_empty_tracker() {
		new_test_ext(MockGenesisConfig::default()).execute_with(|| {
			// v1 state with empty tracker.
			v1::AllowedRelayParents::<Test>::put(v1::AllowedRelayParentsTracker::<Hash, u32> {
				buffer: Default::default(),
				latest_number: 300,
			});

			CurrentSessionIndex::<Test>::set(1);

			<VersionUncheckedMigrateToV2<Test> as UncheckedOnRuntimeUpgrade>::on_runtime_upgrade();

			let new_tracker = AllowedSchedulingParents::<Test>::get();
			assert!(new_tracker.buffer.is_empty());
			assert_eq!(OldestRelayParentSession::<Test>::get(), 1);

			assert_eq!(AllowedRelayParents::<Test>::iter().count(), 0);

			// Verify the MinimumRelayParentNumber was set correctly.
			assert_eq!(MinimumRelayParentNumber::<Test>::get(1).unwrap(), 300);
		});
	}
}
