// This file is part of Substrate.

// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: Apache-2.0

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use crate::extrinsic::ExtrinsicBuilder;
use codec::{Decode, Encode};
use sc_client_api::UsageProvider;
use sp_api::{ApiExt, Core, Metadata, ProvideRuntimeApi};
use sp_runtime::{traits::Block as BlockT, OpaqueExtrinsic};
use std::sync::Arc;
use subxt::{
	client::{OfflineClient, OfflineClientAtBlock},
	config::substrate::{SpecVersionForRange, SubstrateExtrinsicParamsBuilder},
	utils::H256,
	SubstrateConfig,
};

/// Spec and transaction version information required to construct extrinsics offline.
#[derive(Clone, Copy, Debug)]
pub struct RuntimeVersion {
	/// The runtime spec version.
	pub spec_version: u32,
	/// The runtime transaction version.
	pub transaction_version: u32,
}

pub type SubstrateRemarkBuilder = DynamicRemarkBuilder;

/// Remark builder that can be used to build simple extrinsics for FRAME-based runtimes
/// configured with [`SubstrateConfig`].
pub struct DynamicRemarkBuilder {
	offline_client_at_block: OfflineClientAtBlock<SubstrateConfig>,
}

impl DynamicRemarkBuilder {
	/// Initializes a new remark builder from a client.
	///
	/// This will first fetch metadata and runtime version from the runtime and then
	/// construct an offline client that provides the extrinsics.
	pub fn new_from_client<Client, Block>(client: Arc<Client>) -> sc_cli::Result<Self>
	where
		Block: BlockT,
		Client: UsageProvider<Block> + ProvideRuntimeApi<Block>,
		Client::Api: Metadata<Block> + Core<Block>,
	{ unreachable!() 








































}

	/// Constructs a new remark builder for a [`SubstrateConfig`] chain.
	pub fn new(
		metadata: subxt::Metadata,
		genesis_hash: H256,
		runtime_version: RuntimeVersion,
	) -> Self { unreachable!() 



















}
}

impl ExtrinsicBuilder for DynamicRemarkBuilder {
	fn pallet(&self) -> &str { unreachable!() 

}

	fn extrinsic(&self) -> &str { unreachable!() 

}

	fn build(&self, nonce: u32) -> std::result::Result<OpaqueExtrinsic, &'static str> { unreachable!() 



















}
}
