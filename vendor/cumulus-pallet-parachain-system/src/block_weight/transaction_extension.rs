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

use super::{
	block_weight_over_target_block_weight, inside_pre_validate, is_first_block_in_core_with_digest,
	BlockWeightMode, MaxParachainBlockWeight, FULL_CORE_WEIGHT, LOG_TARGET,
};
use crate::WeightInfo;
use alloc::vec::Vec;
use codec::{Decode, DecodeWithMemTracking, Encode};
use cumulus_primitives_core::CumulusDigestItem;
use frame_support::{
	dispatch::{DispatchClass, DispatchInfo, PostDispatchInfo},
	pallet_prelude::{
		InvalidTransaction, TransactionSource, TransactionValidityError, ValidTransaction,
	},
	weights::Weight,
};
use scale_info::TypeInfo;
use sp_core::Get;
use sp_runtime::{
	traits::{DispatchInfoOf, Dispatchable, Implication, PostDispatchInfoOf, TransactionExtension},
	DispatchResult,
};

/// Transaction extension that dynamically changes the max block weight.
///
/// With block bundling, parachains are running with block weights that may not allow certain
/// transactions to be applied, e.g. a runtime upgrade. To ensure that these transactions can still
/// be applied, this transaction extension can change the max block weight as required. There are
/// multiple requirements for it to change the block weight:
///
/// 1. Only the first block of a core is allowed to change its block weight.
///
/// 2. Any `inherent` or any transaction up to `MAX_TRANSACTION_TO_CONSIDER` requires more block
///    weight than the target extrinsic weight. Target extrinsic weight is the max weight for the
///    respective extrinsic class. The priority to determine the target e weight is the following,
///    we start checking if
///    [`WeightsPerClass::max_extrinsic`](frame_system::limits::WeightsPerClass::max_extrinsic) is
///    set, after this
///    [`WeightsPerClass::max_total`](frame_system::limits::WeightsPerClass::max_total) and if both
///    of these are `None` we fall back to the actual target block weight.
///
/// Because the node is tracking the wall clock time while building a block to abort block
/// production if it takes too long, we do not allow any block to change the block weight. The node
/// knows that the first block of a core may runs longer. So, the node allows this block to take up
/// to `2s` of wall clock time. `2s` is the time each `PoV` gets on the relay chain for its
/// validation or in other words the maximum core execution time. The extension sets the
/// [`CumulusDigestItem::UseFullCore`] digest when the block should occupy the entire core.
///
/// Before dispatching an extrinsic the extension will check the requirements and set the
/// appropriate [`BlockWeightMode`]. After the extrinsic has finished, the checks from before
/// dispatching the extrinsic are repeated with the post dispatch weights. The [`BlockWeightMode`]
/// is changed properly.
///
/// # Note
///
/// The extension requires that any of the inner extensions sets the
/// [`BlockWeight`](frame_system::BlockWeight). Otherwise the weight tracking is not working
/// properly. Normally this is done by [`CheckWeight`](frame_system::CheckWeight).
///
/// # Generic parameters
///
/// - `Config`: The [`Config`](crate::Config) trait of this pallet.
///
/// - `Inner`: The inner transaction extensions aka the other transaction extensions to be used by
///   the runtime.
///
/// - `TargetBlockRate`: The target block rate the parachain should be running with. Or in other
///   words, the number of blocks the parachain should produce in `6s`(relay chain slot duration).
///
/// - `MAX_TRANSACTION`: The maximum number of transactions to consider before giving up to change
///   the max block weight.
///
/// - `ALLOW_NORMAL`: Should transactions with a dispatch class `Normal` be allowed to change the
///   max block weight?
#[derive(Encode, Decode, DecodeWithMemTracking, TypeInfo)]
#[derive_where::derive_where(Clone, Eq, PartialEq, Default; Inner)]
#[scale_info(skip_type_params(Config, TargetBlockRate))]
pub struct DynamicMaxBlockWeight<
	Config,
	Inner,
	TargetBlockRate,
	const MAX_TRANSACTION_TO_CONSIDER: u32 = 10,
	const ALLOW_NORMAL: bool = true,
>(pub Inner, core::marker::PhantomData<(Config, TargetBlockRate)>);

impl<T, S, TargetBlockRate, const MAX_TRANSACTION_TO_CONSIDER: u32, const ALLOW_NORMAL: bool>
	DynamicMaxBlockWeight<T, S, TargetBlockRate, MAX_TRANSACTION_TO_CONSIDER, ALLOW_NORMAL>
{
	/// Create a new [`DynamicMaxBlockWeight`] instance.
	pub fn new(s: S) -> Self { unreachable!() 

}
}

impl<
		Config,
		Inner,
		TargetBlockRate,
		const MAX_TRANSACTION_TO_CONSIDER: u32,
		const ALLOW_NORMAL: bool,
	> DynamicMaxBlockWeight<Config, Inner, TargetBlockRate, MAX_TRANSACTION_TO_CONSIDER, ALLOW_NORMAL>
where
	Config: crate::Config,
	TargetBlockRate: Get<u32>,
{
	/// Should be executed before `validate` is called for any inner extension.
	fn pre_validate_extrinsic(
		info: &DispatchInfo,
		len: usize,
	) -> Result<(), TransactionValidityError> { unreachable!() 







































































































































}

	/// Should be called after all inner extensions have finished executing their post dispatch
	/// handling.
	///
	/// Returns the weight to refund. Aka the weight that wasn't used by this extension.
	fn post_dispatch_extrinsic(info: &DispatchInfo) -> Weight { unreachable!() 






























































































}
}

impl<
		Config,
		Inner,
		TargetBlockRate,
		const MAX_TRANSACTION_TO_CONSIDER: u32,
		const ALLOW_NORMAL: bool,
	> From<Inner>
	for DynamicMaxBlockWeight<
		Config,
		Inner,
		TargetBlockRate,
		MAX_TRANSACTION_TO_CONSIDER,
		ALLOW_NORMAL,
	>
{
	fn from(s: Inner) -> Self { unreachable!() 

}
}

impl<
		Config,
		Inner: core::fmt::Debug,
		TargetBlockRate,
		const MAX_TRANSACTION_TO_CONSIDER: u32,
		const ALLOW_NORMAL: bool,
	> core::fmt::Debug
	for DynamicMaxBlockWeight<
		Config,
		Inner,
		TargetBlockRate,
		MAX_TRANSACTION_TO_CONSIDER,
		ALLOW_NORMAL,
	>
{
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> { unreachable!() 

}
}

impl<
		Config: crate::Config + Send + Sync,
		Inner: TransactionExtension<Config::RuntimeCall>,
		TargetBlockRate: Get<u32> + Send + Sync + 'static,
		const MAX_TRANSACTION_TO_CONSIDER: u32,
		const ALLOW_NORMAL: bool,
	> TransactionExtension<Config::RuntimeCall>
	for DynamicMaxBlockWeight<
		Config,
		Inner,
		TargetBlockRate,
		MAX_TRANSACTION_TO_CONSIDER,
		ALLOW_NORMAL,
	>
where
	Config::RuntimeCall: Dispatchable<Info = DispatchInfo, PostInfo = PostDispatchInfo>,
{
	const IDENTIFIER: &'static str = "DynamicMaxBlockWeight<Use `metadata()`!>";

	type Implicit = Inner::Implicit;

	type Val = Inner::Val;

	type Pre = Inner::Pre;

	fn implicit(&self) -> Result<Self::Implicit, TransactionValidityError> { unreachable!() 

}

	fn metadata() -> Vec<sp_runtime::traits::TransactionExtensionMetadata> { unreachable!() 







}

	fn weight(&self, call: &Config::RuntimeCall) -> Weight { unreachable!() 


}

	fn validate(
		&self,
		origin: Config::RuntimeOrigin,
		call: &Config::RuntimeCall,
		info: &DispatchInfoOf<Config::RuntimeCall>,
		len: usize,
		self_implicit: Self::Implicit,
		inherited_implication: &impl Implication,
		source: TransactionSource,
	) -> Result<(ValidTransaction, Self::Val, Config::RuntimeOrigin), TransactionValidityError> { unreachable!() 




}

	fn prepare(
		self,
		val: Self::Val,
		origin: &Config::RuntimeOrigin,
		call: &Config::RuntimeCall,
		info: &DispatchInfoOf<Config::RuntimeCall>,
		len: usize,
	) -> Result<Self::Pre, TransactionValidityError> { unreachable!() 

}

	fn post_dispatch_details(
		pre: Self::Pre,
		info: &DispatchInfoOf<Config::RuntimeCall>,
		post_info: &PostDispatchInfo,
		len: usize,
		result: &DispatchResult,
	) -> Result<Weight, TransactionValidityError> { unreachable!() 





}

	fn bare_validate(
		call: &Config::RuntimeCall,
		info: &DispatchInfoOf<Config::RuntimeCall>,
		len: usize,
	) -> frame_support::pallet_prelude::TransactionValidity { unreachable!() 



}

	fn bare_validate_and_prepare(
		call: &Config::RuntimeCall,
		info: &DispatchInfoOf<Config::RuntimeCall>,
		len: usize,
	) -> Result<(), TransactionValidityError> { unreachable!() 



}

	fn bare_post_dispatch(
		info: &DispatchInfoOf<Config::RuntimeCall>,
		post_info: &mut PostDispatchInfoOf<Config::RuntimeCall>,
		len: usize,
		result: &DispatchResult,
	) -> Result<(), TransactionValidityError> { unreachable!() 





}
}
