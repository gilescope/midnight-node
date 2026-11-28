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
	pallet_prelude::*,
	traits::{Defensive, StorageVersion},
	weights::Weight,
};
use frame_system::pallet_prelude::BlockNumberFor;
use polkadot_primitives::{
	AsyncBackingParams, Balance, ExecutorParams, SessionIndex, LEGACY_MIN_BACKING_VOTES,
	ON_DEMAND_DEFAULT_QUEUE_MAX_SIZE,
};
use sp_runtime::Perbill;

use frame_support::traits::OnRuntimeUpgrade;

use super::v8::V8HostConfiguration;
/// All configuration of the runtime with respect to paras.
#[derive(Clone, Encode, Decode, Debug)]
pub struct V9HostConfiguration<BlockNumber> {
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
	pub on_demand_cores: u32,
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
}

impl<BlockNumber: Default + From<u32>> Default for V9HostConfiguration<BlockNumber> {
	fn default() -> Self { unreachable!() 
















































}
}

mod v8 {
	use super::*;

	#[frame_support::storage_alias]
	pub(crate) type ActiveConfig<T: Config> =
		StorageValue<Pallet<T>, V8HostConfiguration<BlockNumberFor<T>>, OptionQuery>;

	#[frame_support::storage_alias]
	pub(crate) type PendingConfigs<T: Config> = StorageValue<
		Pallet<T>,
		Vec<(SessionIndex, V8HostConfiguration<BlockNumberFor<T>>)>,
		OptionQuery,
	>;
}

mod v9 {
	use super::*;

	#[frame_support::storage_alias]
	pub(crate) type ActiveConfig<T: Config> =
		StorageValue<Pallet<T>, V9HostConfiguration<BlockNumberFor<T>>, OptionQuery>;

	#[frame_support::storage_alias]
	pub(crate) type PendingConfigs<T: Config> = StorageValue<
		Pallet<T>,
		Vec<(SessionIndex, V9HostConfiguration<BlockNumberFor<T>>)>,
		OptionQuery,
	>;
}

pub struct MigrateToV9<T>(core::marker::PhantomData<T>);
impl<T: Config> OnRuntimeUpgrade for MigrateToV9<T> {
	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<Vec<u8>, sp_runtime::TryRuntimeError> { unreachable!() 


}

	fn on_runtime_upgrade() -> Weight { unreachable!() 












}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(_state: Vec<u8>) -> Result<(), sp_runtime::TryRuntimeError> { unreachable!() 







}
}

fn migrate_to_v9<T: Config>() -> Weight { unreachable!() 










































































}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::mock::{new_test_ext, Test};

	#[test]
	fn v9_deserialized_from_actual_data() {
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
	0000300000800000080000000000100000c8000005000000050000000200000002000000000000000000000000005000000010000400000000000000000000000000000000000000000000000000000000000000000000000800000000200000040000000000100000b004000000000000000000001027000080b2e60e80c3c901809698000000000000000000000000000500000014000000040000000100000001010000000006000000640000000200000019000000000000000300000002000000020000000500000002000000"
	];

		let v9 =
			V9HostConfiguration::<polkadot_primitives::BlockNumber>::decode(&mut &raw_config[..])
				.unwrap();

		// We check only a sample of the values here. If we missed any fields or messed up data
		// types that would skew all the fields coming after.
		assert_eq!(v9.max_code_size, 3_145_728);
		assert_eq!(v9.validation_upgrade_cooldown, 2);
		assert_eq!(v9.max_pov_size, 5_242_880);
		assert_eq!(v9.hrmp_channel_max_message_size, 1_048_576);
		assert_eq!(v9.n_delay_tranches, 25);
		assert_eq!(v9.minimum_validation_upgrade_delay, 5);
		assert_eq!(v9.group_rotation_frequency, 20);
		assert_eq!(v9.on_demand_cores, 0);
		assert_eq!(v9.on_demand_base_fee, 10_000_000);
		assert_eq!(v9.minimum_backing_votes, LEGACY_MIN_BACKING_VOTES);
	}

	#[test]
	fn test_migrate_to_v9() {
		// Host configuration has lots of fields. However, in this migration we only add one
		// field. The most important part to check are a couple of the last fields. We also pick
		// extra fields to check arbitrarily, e.g. depending on their position (i.e. the middle) and
		// also their type.
		//
		// We specify only the picked fields and the rest should be provided by the `Default`
		// implementation. That implementation is copied over between the two types and should work
		// fine.
		let v8 = V8HostConfiguration::<polkadot_primitives::BlockNumber> {
			needed_approvals: 69,
			paras_availability_period: 55,
			hrmp_recipient_deposit: 1337,
			max_pov_size: 1111,
			minimum_validation_upgrade_delay: 20,
			..Default::default()
		};

		let mut pending_configs = Vec::new();
		pending_configs.push((100, v8.clone()));
		pending_configs.push((300, v8.clone()));

		new_test_ext(Default::default()).execute_with(|| {
			// Implant the v8 version in the state.
			v8::ActiveConfig::<Test>::set(Some(v8));
			v8::PendingConfigs::<Test>::set(Some(pending_configs));

			migrate_to_v9::<Test>();

			let v9 = v9::ActiveConfig::<Test>::get().unwrap();
			let mut configs_to_check = v9::PendingConfigs::<Test>::get().unwrap();
			configs_to_check.push((0, v9.clone()));

			for (_, v8) in configs_to_check {
				#[rustfmt::skip]
				{
					assert_eq!(v8.max_code_size                            , v9.max_code_size);
					assert_eq!(v8.max_head_data_size                       , v9.max_head_data_size);
					assert_eq!(v8.max_upward_queue_count                   , v9.max_upward_queue_count);
					assert_eq!(v8.max_upward_queue_size                    , v9.max_upward_queue_size);
					assert_eq!(v8.max_upward_message_size                  , v9.max_upward_message_size);
					assert_eq!(v8.max_upward_message_num_per_candidate     , v9.max_upward_message_num_per_candidate);
					assert_eq!(v8.hrmp_max_message_num_per_candidate       , v9.hrmp_max_message_num_per_candidate);
					assert_eq!(v8.validation_upgrade_cooldown              , v9.validation_upgrade_cooldown);
					assert_eq!(v8.validation_upgrade_delay                 , v9.validation_upgrade_delay);
					assert_eq!(v8.max_pov_size                             , v9.max_pov_size);
					assert_eq!(v8.max_downward_message_size                , v9.max_downward_message_size);
					assert_eq!(v8.hrmp_max_parachain_outbound_channels     , v9.hrmp_max_parachain_outbound_channels);
					assert_eq!(v8.hrmp_sender_deposit                      , v9.hrmp_sender_deposit);
					assert_eq!(v8.hrmp_recipient_deposit                   , v9.hrmp_recipient_deposit);
					assert_eq!(v8.hrmp_channel_max_capacity                , v9.hrmp_channel_max_capacity);
					assert_eq!(v8.hrmp_channel_max_total_size              , v9.hrmp_channel_max_total_size);
					assert_eq!(v8.hrmp_max_parachain_inbound_channels      , v9.hrmp_max_parachain_inbound_channels);
					assert_eq!(v8.hrmp_channel_max_message_size            , v9.hrmp_channel_max_message_size);
					assert_eq!(v8.code_retention_period                    , v9.code_retention_period);
					assert_eq!(v8.on_demand_cores                          , v9.on_demand_cores);
					assert_eq!(v8.on_demand_retries                        , v9.on_demand_retries);
					assert_eq!(v8.group_rotation_frequency                 , v9.group_rotation_frequency);
					assert_eq!(v8.paras_availability_period                , v9.paras_availability_period);
					assert_eq!(v8.scheduling_lookahead                     , v9.scheduling_lookahead);
					assert_eq!(v8.max_validators_per_core                  , v9.max_validators_per_core);
					assert_eq!(v8.max_validators                           , v9.max_validators);
					assert_eq!(v8.dispute_period                           , v9.dispute_period);
					assert_eq!(v8.no_show_slots                            , v9.no_show_slots);
					assert_eq!(v8.n_delay_tranches                         , v9.n_delay_tranches);
					assert_eq!(v8.zeroth_delay_tranche_width               , v9.zeroth_delay_tranche_width);
					assert_eq!(v8.needed_approvals                         , v9.needed_approvals);
					assert_eq!(v8.relay_vrf_modulo_samples                 , v9.relay_vrf_modulo_samples);
					assert_eq!(v8.pvf_voting_ttl                           , v9.pvf_voting_ttl);
					assert_eq!(v8.minimum_validation_upgrade_delay         , v9.minimum_validation_upgrade_delay);
					assert_eq!(v8.async_backing_params.allowed_ancestry_len, v9.async_backing_params.allowed_ancestry_len);
					assert_eq!(v8.async_backing_params.max_candidate_depth , v9.async_backing_params.max_candidate_depth);
					assert_eq!(v8.executor_params						   , v9.executor_params);
				    assert_eq!(v8.minimum_backing_votes					   , v9.minimum_backing_votes);
				}; // ; makes this a statement. `rustfmt::skip` cannot be put on an expression.
			}
		});
	}

	// Test that migration doesn't panic in case there're no pending configurations upgrades in
	// pallet's storage.
	#[test]
	fn test_migrate_to_v9_no_pending() {
		let v8 = V8HostConfiguration::<polkadot_primitives::BlockNumber>::default();

		new_test_ext(Default::default()).execute_with(|| {
			// Implant the v8 version in the state.
			v8::ActiveConfig::<Test>::set(Some(v8));
			// Ensure there're no pending configs.
			v8::PendingConfigs::<Test>::set(None);

			// Shouldn't fail.
			migrate_to_v9::<Test>();
		});
	}
}
