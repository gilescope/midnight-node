// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Cumulus.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Provides functionality to dynamically calculate the block weight for a parachain.
//!
//! With block bundling, parachains are relatively free to choose whatever block interval they want.
//! The block interval is the time between individual blocks. The available resources per block (max
//! block weight) depend on the number of cores allocated to the parachain on the relay chain. Each
//! relay chain cores provides an execution time of `2s` and a storage size of `10MiB`. Depending on
//! the desired number of blocks to produce, the resources need to be divided between the individual
//! blocks. With small blocks that do not have that many resources available, a problem may arises
//! for bigger transactions not fitting into blocks anymore, e.g. a runtime upgrade. For these cases
//! the weight of a block can be increased to use the weight of a full core. Only the first block of
//! a core is allowed to increase its weight to use the full core weight. In the case of the first
//! block using the full core weight, there will be no further block build on the same core. This is
//! signaled to the node by setting the [`CumulusDigestItem::UseFullCore`] digest item.`
//!
//! The [`MaxParachainBlockWeight`] provides a [`Get`] implementation that will return the max block
//! weight as determined by the [`DynamicMaxBlockWeight`] transaction extension.
//!
//! [`DynamicMaxBlockWeightHooks`] needs to be registered as a pre-inherent hook. It is used to
//! handle the weight consumption of `on_initialize` and change the block weight mode based on the
//! consumed weight.
//!
//! # Setup
//!
//! Setup the transaction extension:
#![doc = docify::embed!("src/block_weight/mock.rs", tx_extension_setup)]
//! Setting up `MaximumBlockWeight`:
#![doc = docify::embed!("src/block_weight/mock.rs", max_block_weight_setup)]
//! Registering of the `PreInherents` hook:
#![doc = docify::embed!("src/block_weight/mock.rs", pre_inherents_setup)]
//! # Weight per context
//!
//! Depending on the context, [`MaxParachainBlockWeight`] may return a different max weight. The
//! max weight is only allowed to change in the first block of a core. Otherwise, all blocks need to
//! follow the target block weight determined based on the number of cores and the target block
//! rate. In the case of a first block, the following contexts may allow to access the full core
//! weight:
//!
//! - `on_initialize`: All logic that runs in this context up to the execution of `inherents` will
//!   get access to the full core weight.
//! - `inherents`: Inherents also have access to the full core weight.
//! - `on_poll`: Only gets access to the target block weight.
//! - `transactions`: May get access to the full core weight, depends if they enable the access to
//!   the full core weight based on the logic of [`DynamicMaxBlockWeight`].
//! - `on_finalize`/`on_idle`: Only gets access to the target block weight.
//!
//! If any context that allows to use the full core weight, pushes the used block weight above the
//! target block weight, all other contexts will get access to the full core weight.

use crate::{Config, PreviousCoreCount};
use codec::{Decode, Encode};
use core::marker::PhantomData;
use cumulus_primitives_core::CumulusDigestItem;
use frame_support::{
	weights::{constants::WEIGHT_REF_TIME_PER_SECOND, Weight},
	CloneNoBound, DebugNoBound,
};
use frame_system::pallet_prelude::BlockNumberFor;
use polkadot_primitives::{executor_params::DEFAULT_BACKING_EXECUTION_TIMEOUT, MAX_POV_SIZE};
use scale_info::TypeInfo;
use sp_core::Get;
use sp_runtime::Digest;

#[cfg(test)]
mod mock;
pub mod pre_inherents_hook;
#[cfg(test)]
mod tests;
pub mod transaction_extension;

pub use pre_inherents_hook::DynamicMaxBlockWeightHooks;
pub use transaction_extension::DynamicMaxBlockWeight;

const LOG_TARGET: &str = "runtime::parachain-system::block-weight";

/// Maximum ref time per core
const MAX_REF_TIME_PER_CORE_NS: u64 =
	DEFAULT_BACKING_EXECUTION_TIMEOUT.as_secs() * WEIGHT_REF_TIME_PER_SECOND;

/// The available weight per core on the relay chain.
pub(crate) const FULL_CORE_WEIGHT: Weight =
	Weight::from_parts(MAX_REF_TIME_PER_CORE_NS, MAX_POV_SIZE as u64);

// Is set to `true` when we are currently inside of `pre_validate_extrinsic`.
//
// Forces `MaxParachainBlockWeight::get()` to return fractional weight, enabling detection of
// transactions that exceed the fractional target limit.
environmental::environmental!(inside_pre_validate: bool);

/// The current block weight mode.
///
/// Based on this mode [`MaxParachainBlockWeight`] determines the current allowed block weight.
#[derive(DebugNoBound, Encode, Decode, CloneNoBound, TypeInfo, PartialEq)]
#[scale_info(skip_type_params(T))]
pub enum BlockWeightMode<T: Config> {
	/// The block is allowed to use the weight of a full core.
	FullCore {
		/// The block in which this mode was set. Is used to determine if this is maybe stale mode
		/// setting, e.g. when running `validate_block`.
		context: BlockNumberFor<T>,
	},
	/// The current active transaction is allowed to use the weight of a full core.
	PotentialFullCore {
		/// The block in which this mode was set. Is used to determine if this is maybe stale mode
		/// setting, e.g. when running `validate_block`.
		context: BlockNumberFor<T>,
		/// The index of the first transaction.
		///
		/// Stays `None` for all inherents until there is the first transaction.
		first_transaction_index: Option<u32>,
		/// The target weight that was used to determine that the extrinsic is above this limit.
		target_weight: Weight,
	},
	/// The block is only allowed to consume its fraction of the core.
	///
	/// How much each block is allowed to consume, depends on the target number of blocks and the
	/// available cores on the relay chain.
	FractionOfCore {
		/// The block in which this mode was set. Is used to determine if this is maybe stale mode
		/// setting, e.g. when running `validate_block`.
		context: BlockNumberFor<T>,
		/// The index of the first transaction.
		///
		/// Stays `None` for all inherents until there is the first transaction.
		first_transaction_index: Option<u32>,
	},
}

impl<T: Config> BlockWeightMode<T> {
	/// Check if this mode is stale, aka was set in a previous block.
	fn is_stale(&self) -> bool { unreachable!() 



}

	/// Returns the context (block) in which this mode was set.
	fn context(&self) -> BlockNumberFor<T> { unreachable!() 





}

	/// Create a new instance of `Self::FullCore`.
	pub(crate) fn full_core() -> Self { unreachable!() 

}

	/// Create new instance of `Self::FractionOfCore`.
	pub(crate) fn fraction_of_core(first_transaction_index: Option<u32>) -> Self { unreachable!() 




}

	/// Create new instance of `Self::PotentialFullCore`.
	pub(crate) fn potential_full_core(
		first_transaction_index: Option<u32>,
		target_weight: Weight,
	) -> Self { unreachable!() 





}
}

/// Calculates the maximum block weight for a parachain.
///
/// Based on the available cores and the number of desired blocks a block weight is calculated.
///
/// The max block weight is partly dynamic and controlled via the [`DynamicMaxBlockWeight`]
/// transaction extension. The transaction extension is communicating the desired max block weight
/// using the [`BlockWeightMode`].
pub struct MaxParachainBlockWeight<Config, TargetBlockRate>(PhantomData<(Config, TargetBlockRate)>);

impl<Config: crate::Config, TargetBlockRate: Get<u32>>
	MaxParachainBlockWeight<Config, TargetBlockRate>
{
	/// Returns the target block weight for one block.
	pub(crate) fn target_block_weight() -> Weight { unreachable!() 


}

	/// Same as [`Self::target_block_weight`], but takes the `digests` directly.
	fn target_block_weight_with_digest(digest: &Digest) -> Weight { unreachable!() 



























}
}

impl<Config: crate::Config, TargetBlockRate: Get<u32>> Get<Weight>
	for MaxParachainBlockWeight<Config, TargetBlockRate>
{
	fn get() -> Weight { unreachable!() 


















































}
}

/// Is this the first block in a core?
fn is_first_block_in_core<T: Config>() -> Option<bool> { unreachable!() 


}

/// Is this the first block in a core? (takes digest as parameter)
///
/// Returns `None` if the [`CumulusDigestItem::BlockBundleInfo`] digest is not set.
fn is_first_block_in_core_with_digest(digest: &Digest) -> Option<bool> { unreachable!() 

}

/// Is the `BlockWeight` already above the target block weight?
///
/// Returns `None` if the [`CumulusDigestItem::BlockBundleInfo`] digest is not set.
fn block_weight_over_target_block_weight<T: Config, TargetBlockRate: Get<u32>>() -> bool { unreachable!() 





}
