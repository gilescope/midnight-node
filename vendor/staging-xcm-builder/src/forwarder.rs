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

//! XCM adapters for the accumulate-and-forward pallet.
//!
//! - [`TeleportForwarderForAccountId32`]: accumulation-account-side forwarding adapter.

use alloc::vec;
use core::marker::PhantomData;
use frame_support::{
	storage::{with_transaction, TransactionOutcome},
	traits::Get,
	BoundedVec,
};
use sp_runtime::DispatchError;
use xcm::latest::{prelude::*, AssetTransferFilter};
use xcm_executor::XcmExecutor;

const LOG_TARGET: &str = "xcm::accumulate-forward";

/// XCM adapter that implements [`pallet_accumulate_and_forward::Forwarder`] for AccountId32-type
/// source accounts by teleporting native tokens to a target account on a destination chain.
/// Local-execution failures roll back all local state changes. Once the local executor reports
/// success, the message is queued and any destination-side rejection results in trapped assets
/// at the destination with no automatic recovery path.
///
/// NOTE: This adapter passes `Weight::MAX` to the XCM executor, relying on the call site to
/// enforce a weight budget before invoking it. It is designed to be called only from rate-limited
/// internal hooks such as `on_idle` and should never be wired to user-callable extrinsics.
pub struct TeleportForwarderForAccountId32<XcmConfig, Dest, NativeAsset, StagingLocation>(
	PhantomData<(XcmConfig, Dest, NativeAsset, StagingLocation)>,
);

impl<XcmConfig, Dest, NativeAsset, StagingLocation, AccountId, Balance>
	pallet_accumulate_and_forward::Forwarder<AccountId, Balance>
	for TeleportForwarderForAccountId32<XcmConfig, Dest, NativeAsset, StagingLocation>
where
	XcmConfig: xcm_executor::Config,
	Dest: Get<Location>,
	NativeAsset: Get<Location>,
	StagingLocation: Get<InteriorLocation>,
	AccountId: Into<[u8; 32]> + Clone,
	Balance: Into<u128> + Copy,
{
	fn forward(source: AccountId, amount: Balance) -> Result<(), ()> { unreachable!() 















































}
}
