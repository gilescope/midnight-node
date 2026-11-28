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
	block_weight_over_target_block_weight, is_first_block_in_core, BlockWeightMode, LOG_TARGET,
};
use crate::block_weight::FULL_CORE_WEIGHT;
use cumulus_primitives_core::CumulusDigestItem;
use frame_support::{migrations::MultiStepMigrator, traits::PreInherents};
use sp_core::Get;

/// A pre-inherent hook that may increases max block weight after `on_initialize`.
///
/// The hook is called before applying the first inherent. It checks the used block weight of
/// `on_initialize`. If the used block weight is above the target block weight, the hook will set
/// the [`CumulusDigestItem::UseFullCore`] digest. Regardless on if this is the first block in a
/// core or not. This is done to inform the node that this is the last block for the current core.
pub struct DynamicMaxBlockWeightHooks<Config, TargetBlockRate>(
	pub core::marker::PhantomData<(Config, TargetBlockRate)>,
);

impl<Config, TargetBlockRate> PreInherents for DynamicMaxBlockWeightHooks<Config, TargetBlockRate>
where
	Config: crate::Config,
	TargetBlockRate: Get<u32>,
{
	fn pre_inherents() { unreachable!() 

















































}
}
