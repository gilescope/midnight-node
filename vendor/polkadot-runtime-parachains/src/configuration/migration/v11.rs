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

//! A module that is responsible for migration of storage.

use crate::configuration::{self, Config, Pallet};
use alloc::vec::Vec;
use frame_support::{
	migrations::VersionedMigration,
	pallet_prelude::*,
	traits::{Defensive, UncheckedOnRuntimeUpgrade},
	weights::Weight,
};
use frame_system::pallet_prelude::BlockNumberFor;
use polkadot_primitives::{
	ApprovalVotingParams, AsyncBackingParams, ExecutorParams, NodeFeatures, SessionIndex,
	LEGACY_MIN_BACKING_VOTES, ON_DEMAND_DEFAULT_QUEUE_MAX_SIZE,
};

use polkadot_core_primitives::Balance;
use sp_arithmetic::Perbill;

use super::v10::V10HostConfiguration;

#[derive(Clone, Encode, PartialEq, Decode, Debug)]
pub struct V11HostConfiguration<BlockNumber> {
	pub max_code_size: u32,
	pub max_head_data_size: u32,
	pub max_upward_queue_count: u32,
	pub max_upward_queue_size: u32,
	pub max_upward_message_size: u32,
	pub max_upward_message_num_per_candidate: u32,
	pub hrmp_max_message_num_per_candidate: u32,
	pub validation_upgrade_cooldown: BlockNumber,
	pub validation_upgrade_delay: BlockNumber,
	pub async_backing_params: AsyncBackingParams,
	pub max_pov_size: u32,
	pub max_downward_message_size: u32,
	pub hrmp_max_parachain_outbound_channels: u32,
	pub hrmp_sender_deposit: Balance,
	pub hrmp_recipient_deposit: Balance,
	pub hrmp_channel_max_capacity: u32,
	pub hrmp_channel_max_total_size: u32,
	pub hrmp_max_parachain_inbound_channels: u32,
	pub hrmp_channel_max_message_size: u32,
	pub executor_params: ExecutorParams,
	pub code_retention_period: BlockNumber,
	pub coretime_cores: u32,
	pub on_demand_retries: u32,
	pub on_demand_queue_max_size: u32,
	pub on_demand_target_queue_utilization: Perbill,
	pub on_demand_fee_variability: Perbill,
	pub on_demand_base_fee: Balance,
	pub on_demand_ttl: BlockNumber,
	pub group_rotation_frequency: BlockNumber,
	pub paras_availability_period: BlockNumber,
	pub scheduling_lookahead: u32,
	pub max_validators_per_core: Option<u32>,
	pub max_validators: Option<u32>,
	pub dispute_period: SessionIndex,
	pub dispute_post_conclusion_acceptance_period: BlockNumber,
	pub no_show_slots: u32,
	pub n_delay_tranches: u32,
	pub zeroth_delay_tranche_width: u32,
	pub needed_approvals: u32,
	pub relay_vrf_modulo_samples: u32,
	pub pvf_voting_ttl: SessionIndex,
	pub minimum_validation_upgrade_delay: BlockNumber,
	pub minimum_backing_votes: u32,
	pub node_features: NodeFeatures,
	pub approval_voting_params: ApprovalVotingParams,
}

impl<BlockNumber: Default + From<u32>> Default for V11HostConfiguration<BlockNumber> {
	fn default() -> Self { unreachable!() 


















































}
}

mod v10 {
	use super::*;

	#[frame_support::storage_alias]
	pub(crate) type ActiveConfig<T: Config> =
		StorageValue<Pallet<T>, V10HostConfiguration<BlockNumberFor<T>>, OptionQuery>;

	#[frame_support::storage_alias]
	pub(crate) type PendingConfigs<T: Config> = StorageValue<
		Pallet<T>,
		Vec<(SessionIndex, V10HostConfiguration<BlockNumberFor<T>>)>,
		OptionQuery,
	>;
}

mod v11 {
	use super::*;

	#[frame_support::storage_alias]
	pub(crate) type ActiveConfig<T: Config> =
		StorageValue<Pallet<T>, V11HostConfiguration<BlockNumberFor<T>>, OptionQuery>;

	#[frame_support::storage_alias]
	pub(crate) type PendingConfigs<T: Config> = StorageValue<
		Pallet<T>,
		Vec<(SessionIndex, V11HostConfiguration<BlockNumberFor<T>>)>,
		OptionQuery,
	>;
}

pub type MigrateToV11<T> = VersionedMigration<
	10,
	11,
	UncheckedMigrateToV11<T>,
	Pallet<T>,
	<T as frame_system::Config>::DbWeight,
>;

pub struct UncheckedMigrateToV11<T>(core::marker::PhantomData<T>);
impl<T: Config> UncheckedOnRuntimeUpgrade for UncheckedMigrateToV11<T> {
	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> { unreachable!() 


}

	fn on_runtime_upgrade() -> Weight { unreachable!() 






}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(_state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> { unreachable!() 







}
}

fn migrate_to_v11<T: Config>() -> Weight { unreachable!() 














































































}

#[cfg(test)]
mod tests {
	use polkadot_primitives::LEGACY_MIN_BACKING_VOTES;

	use super::*;
	use crate::mock::{new_test_ext, Test};

	#[test]
	fn v11_deserialized_from_actual_data() {
		// Example how to get new `raw_config`:
		// We'll obtain the raw_config at a specified a block
		// Steps:
		// 1. Go to Polkadot.js -> Developer -> Chain state -> Storage: https://polkadot.js.org/apps/#/chainstate
		// 2. Set these parameters:
		//   2.1. selected state query: configuration; activeConfig():
		//        PolkadotRuntimeParachainsConfigurationHostConfiguration
		//   2.2. blockhash to query at:
		//        0xf89d3ab5312c5f70d396dc59612f0aa65806c798346f9db4b35278baed2e0e53 (the hash of
		//        the block)
		//   2.3. Note the value of encoded storage key ->
		//        0x06de3d8a54d27e44a9d5ce189618f22db4b49d95320d9021994c850f25b8e385 for the
		// referenced        block.
		//   2.4. You'll also need the decoded values to update the test.
		// 3. Go to Polkadot.js -> Developer -> Chain state -> Raw storage
		//   3.1 Enter the encoded storage key and you get the raw config.

		// This exceeds the maximal line width length, but that's fine, since this is not code and
		// doesn't need to be read and also leaving it as one line allows to easily copy it.
		let raw_config =
	hex_literal::hex!["
	0000300000800000080000000000100000c8000005000000050000000200000002000000000000000000000000005000000010000400000000000000000000000000000000000000000000000000000000000000000000000800000000200000040000000000100000b004000000000000000000001027000080b2e60e80c3c9018096980000000000000000000000000005000000140000000400000001000000010100000000060000006400000002000000190000000000000002000000020000000200000005000000020000000001000000"
	];

		let v11 =
			V11HostConfiguration::<polkadot_primitives::BlockNumber>::decode(&mut &raw_config[..])
				.unwrap();

		// We check only a sample of the values here. If we missed any fields or messed up data
		// types that would skew all the fields coming after.
		assert_eq!(v11.max_code_size, 3_145_728);
		assert_eq!(v11.validation_upgrade_cooldown, 2);
		assert_eq!(v11.max_pov_size, 5_242_880);
		assert_eq!(v11.hrmp_channel_max_message_size, 1_048_576);
		assert_eq!(v11.n_delay_tranches, 25);
		assert_eq!(v11.minimum_validation_upgrade_delay, 5);
		assert_eq!(v11.group_rotation_frequency, 20);
		assert_eq!(v11.coretime_cores, 0);
		assert_eq!(v11.on_demand_base_fee, 10_000_000);
		assert_eq!(v11.minimum_backing_votes, LEGACY_MIN_BACKING_VOTES);
		assert_eq!(v11.approval_voting_params.max_approval_coalesce_count, 1);
	}

	#[test]
	fn test_migrate_to_v11() {
		// Host configuration has lots of fields. However, in this migration we only add one
		// field. The most important part to check are a couple of the last fields. We also pick
		// extra fields to check arbitrarily, e.g. depending on their position (i.e. the middle) and
		// also their type.
		//
		// We specify only the picked fields and the rest should be provided by the `Default`
		// implementation. That implementation is copied over between the two types and should work
		// fine.
		let v10 = V10HostConfiguration::<polkadot_primitives::BlockNumber> {
			needed_approvals: 69,
			paras_availability_period: 55,
			hrmp_recipient_deposit: 1337,
			max_pov_size: 1111,
			minimum_validation_upgrade_delay: 20,
			..Default::default()
		};

		let mut pending_configs = Vec::new();
		pending_configs.push((100, v10.clone()));
		pending_configs.push((300, v10.clone()));

		new_test_ext(Default::default()).execute_with(|| {
			// Implant the v10 version in the state.
			v10::ActiveConfig::<Test>::set(Some(v10.clone()));
			v10::PendingConfigs::<Test>::set(Some(pending_configs));

			migrate_to_v11::<Test>();

			let v11 = v11::ActiveConfig::<Test>::get().unwrap();
			assert_eq!(v11.approval_voting_params.max_approval_coalesce_count, 1);

			let mut configs_to_check = v11::PendingConfigs::<Test>::get().unwrap();
			configs_to_check.push((0, v11.clone()));

			for (_, v11) in configs_to_check {
				#[rustfmt::skip]
				{
					assert_eq!(v10.max_code_size                            , v11.max_code_size);
					assert_eq!(v10.max_head_data_size                       , v11.max_head_data_size);
					assert_eq!(v10.max_upward_queue_count                   , v11.max_upward_queue_count);
					assert_eq!(v10.max_upward_queue_size                    , v11.max_upward_queue_size);
					assert_eq!(v10.max_upward_message_size                  , v11.max_upward_message_size);
					assert_eq!(v10.max_upward_message_num_per_candidate     , v11.max_upward_message_num_per_candidate);
					assert_eq!(v10.hrmp_max_message_num_per_candidate       , v11.hrmp_max_message_num_per_candidate);
					assert_eq!(v10.validation_upgrade_cooldown              , v11.validation_upgrade_cooldown);
					assert_eq!(v10.validation_upgrade_delay                 , v11.validation_upgrade_delay);
					assert_eq!(v10.max_pov_size                             , v11.max_pov_size);
					assert_eq!(v10.max_downward_message_size                , v11.max_downward_message_size);
					assert_eq!(v10.hrmp_max_parachain_outbound_channels     , v11.hrmp_max_parachain_outbound_channels);
					assert_eq!(v10.hrmp_sender_deposit                      , v11.hrmp_sender_deposit);
					assert_eq!(v10.hrmp_recipient_deposit                   , v11.hrmp_recipient_deposit);
					assert_eq!(v10.hrmp_channel_max_capacity                , v11.hrmp_channel_max_capacity);
					assert_eq!(v10.hrmp_channel_max_total_size              , v11.hrmp_channel_max_total_size);
					assert_eq!(v10.hrmp_max_parachain_inbound_channels      , v11.hrmp_max_parachain_inbound_channels);
					assert_eq!(v10.hrmp_channel_max_message_size            , v11.hrmp_channel_max_message_size);
					assert_eq!(v10.code_retention_period                    , v11.code_retention_period);
					assert_eq!(v10.on_demand_cores                          , v11.coretime_cores);
					assert_eq!(v10.on_demand_retries                        , v11.on_demand_retries);
					assert_eq!(v10.group_rotation_frequency                 , v11.group_rotation_frequency);
					assert_eq!(v10.paras_availability_period                , v11.paras_availability_period);
					assert_eq!(v10.scheduling_lookahead                     , v11.scheduling_lookahead);
					assert_eq!(v10.max_validators_per_core                  , v11.max_validators_per_core);
					assert_eq!(v10.max_validators                           , v11.max_validators);
					assert_eq!(v10.dispute_period                           , v11.dispute_period);
					assert_eq!(v10.no_show_slots                            , v11.no_show_slots);
					assert_eq!(v10.n_delay_tranches                         , v11.n_delay_tranches);
					assert_eq!(v10.zeroth_delay_tranche_width               , v11.zeroth_delay_tranche_width);
					assert_eq!(v10.needed_approvals                         , v11.needed_approvals);
					assert_eq!(v10.relay_vrf_modulo_samples                 , v11.relay_vrf_modulo_samples);
					assert_eq!(v10.pvf_voting_ttl                           , v11.pvf_voting_ttl);
					assert_eq!(v10.minimum_validation_upgrade_delay         , v11.minimum_validation_upgrade_delay);
					assert_eq!(v10.async_backing_params.allowed_ancestry_len, v11.async_backing_params.allowed_ancestry_len);
					assert_eq!(v10.async_backing_params.max_candidate_depth , v11.async_backing_params.max_candidate_depth);
					assert_eq!(v10.executor_params						    , v11.executor_params);
				    assert_eq!(v10.minimum_backing_votes					, v11.minimum_backing_votes);
				}; // ; makes this a statement. `rustfmt::skip` cannot be put on an expression.
			}
		});
	}

	// Test that migration doesn't panic in case there're no pending configurations upgrades in
	// pallet's storage.
	#[test]
	fn test_migrate_to_v11_no_pending() {
		let v10 = V10HostConfiguration::<polkadot_primitives::BlockNumber>::default();

		new_test_ext(Default::default()).execute_with(|| {
			// Implant the v10 version in the state.
			v10::ActiveConfig::<Test>::set(Some(v10));
			// Ensure there're no pending configs.
			v11::PendingConfigs::<Test>::set(None);

			// Shouldn't fail.
			migrate_to_v11::<Test>();
		});
	}
}
