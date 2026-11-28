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

//! Adapters to work with [`frame_support::traits::fungible`] through XCM.

use super::MintLocation;
use alloc::boxed::Box;
use core::{fmt::Debug, marker::PhantomData, result};
use frame_support::{
	defensive_assert,
	traits::{
		tokens::{
			fungible,
			imbalance::{ImbalanceAccounting, UnsafeManualAccounting},
			Fortitude::Polite,
			Precision::Exact,
			Preservation::Expendable,
			Provenance::Minted,
		},
		Get, Imbalance as ImbalanceT,
	},
};
use xcm::latest::prelude::*;
use xcm_executor::{
	traits::{ConvertLocation, Error as MatchError, MatchesFungible, TransactAsset},
	AssetsInHolding,
};

/// [`TransactAsset`] implementation that allows the use of a [`fungible`] implementation for
/// handling an asset in the XCM executor.
/// Only works for transfers.
pub struct FungibleTransferAdapter<Fungible, Matcher, AccountIdConverter, AccountId>(
	PhantomData<(Fungible, Matcher, AccountIdConverter, AccountId)>,
);
impl<
		Fungible: fungible::Mutate<AccountId>,
		Matcher: MatchesFungible<Fungible::Balance>,
		AccountIdConverter: ConvertLocation<AccountId>,
		AccountId: Eq + Clone + Debug,
	> TransactAsset for FungibleTransferAdapter<Fungible, Matcher, AccountIdConverter, AccountId>
{
	fn internal_transfer_asset(
		what: &Asset,
		from: &Location,
		to: &Location,
		_context: &XcmContext,
	) -> result::Result<Asset, XcmError> { unreachable!() 



















}
}

/// [`TransactAsset`] implementation that allows the use of a [`fungible`] implementation for
/// handling an asset in the XCM executor.
/// Works for everything but transfers.
pub struct FungibleMutateAdapter<Fungible, Matcher, AccountIdConverter, AccountId, CheckingAccount>(
	PhantomData<(Fungible, Matcher, AccountIdConverter, AccountId, CheckingAccount)>,
);

impl<
		Fungible: fungible::Mutate<AccountId>,
		Matcher: MatchesFungible<Fungible::Balance>,
		AccountIdConverter: ConvertLocation<AccountId>,
		AccountId: Eq + Clone + Debug,
		CheckingAccount: Get<Option<(AccountId, MintLocation)>>,
	> FungibleMutateAdapter<Fungible, Matcher, AccountIdConverter, AccountId, CheckingAccount>
{
	fn can_accrue_checked(checking_account: AccountId, amount: Fungible::Balance) -> XcmResult { unreachable!() 









}

	fn can_reduce_checked(checking_account: AccountId, amount: Fungible::Balance) -> XcmResult { unreachable!() 










}

	fn accrue_checked(checking_account: AccountId, amount: Fungible::Balance) { unreachable!() 


}

	fn reduce_checked(checking_account: AccountId, amount: Fungible::Balance) { unreachable!() 


}
}

impl<
		Fungible: fungible::Inspect<AccountId, Balance: 'static>
			+ fungible::Mutate<AccountId>
			+ fungible::Balanced<AccountId, OnDropCredit: 'static, OnDropDebt: 'static>,
		Matcher: MatchesFungible<Fungible::Balance>,
		AccountIdConverter: ConvertLocation<AccountId>,
		AccountId: Eq + Clone + Debug,
		CheckingAccount: Get<Option<(AccountId, MintLocation)>>,
	> TransactAsset
	for FungibleMutateAdapter<Fungible, Matcher, AccountIdConverter, AccountId, CheckingAccount>
where
	fungible::Imbalance<
		<Fungible as fungible::Inspect<AccountId>>::Balance,
		<Fungible as fungible::Balanced<AccountId>>::OnDropCredit,
		<Fungible as fungible::Balanced<AccountId>>::OnDropDebt,
	>: ImbalanceAccounting<u128>,
{
	fn can_check_in(origin: &Location, what: &Asset, _context: &XcmContext) -> XcmResult { unreachable!() 
















}

	fn check_in(origin: &Location, what: &Asset, _context: &XcmContext) { unreachable!() 
















}

	fn can_check_out(dest: &Location, what: &Asset, _context: &XcmContext) -> XcmResult { unreachable!() 
















}

	fn check_out(dest: &Location, what: &Asset, _context: &XcmContext) { unreachable!() 

















}

	fn deposit_asset(
		mut what: AssetsInHolding,
		who: &Location,
		_context: Option<&XcmContext>,
	) -> Result<(), (AssetsInHolding, XcmError)> { unreachable!() 































}

	fn withdraw_asset(
		what: &Asset,
		who: &Location,
		_context: Option<&XcmContext>,
	) -> result::Result<AssetsInHolding, XcmError> { unreachable!() 













}

	fn mint_asset(what: &Asset, context: &XcmContext) -> Result<AssetsInHolding, XcmError> { unreachable!() 








}
}

/// [`TransactAsset`] implementation that allows the use of a [`fungible`] implementation for
/// handling an asset in the XCM executor.
/// Works for everything, transfers and teleport bookkeeping.
pub struct FungibleAdapter<Fungible, Matcher, AccountIdConverter, AccountId, CheckingAccount>(
	PhantomData<(Fungible, Matcher, AccountIdConverter, AccountId, CheckingAccount)>,
);
impl<
		Fungible: fungible::Inspect<AccountId, Balance: 'static>
			+ fungible::Mutate<AccountId>
			+ fungible::Balanced<AccountId, OnDropCredit: 'static, OnDropDebt: 'static>,
		Matcher: MatchesFungible<Fungible::Balance>,
		AccountIdConverter: ConvertLocation<AccountId>,
		AccountId: Eq + Clone + Debug,
		CheckingAccount: Get<Option<(AccountId, MintLocation)>>,
	> TransactAsset
	for FungibleAdapter<Fungible, Matcher, AccountIdConverter, AccountId, CheckingAccount>
where
	fungible::Imbalance<
		<Fungible as fungible::Inspect<AccountId>>::Balance,
		<Fungible as fungible::Balanced<AccountId>>::OnDropCredit,
		<Fungible as fungible::Balanced<AccountId>>::OnDropDebt,
	>: ImbalanceAccounting<u128>,
{
	fn can_check_in(origin: &Location, what: &Asset, context: &XcmContext) -> XcmResult { unreachable!() 







}

	fn check_in(origin: &Location, what: &Asset, context: &XcmContext) { unreachable!() 







}

	fn can_check_out(dest: &Location, what: &Asset, context: &XcmContext) -> XcmResult { unreachable!() 







}

	fn check_out(dest: &Location, what: &Asset, context: &XcmContext) { unreachable!() 







}

	fn deposit_asset(
		what: AssetsInHolding,
		who: &Location,
		context: Option<&XcmContext>,
	) -> Result<(), (AssetsInHolding, XcmError)> { unreachable!() 







}

	fn withdraw_asset(
		what: &Asset,
		who: &Location,
		maybe_context: Option<&XcmContext>,
	) -> result::Result<AssetsInHolding, XcmError> { unreachable!() 







}

	fn internal_transfer_asset(
		what: &Asset,
		from: &Location,
		to: &Location,
		context: &XcmContext,
	) -> result::Result<Asset, XcmError> { unreachable!() 



}

	fn mint_asset(what: &Asset, context: &XcmContext) -> result::Result<AssetsInHolding, XcmError> { unreachable!() 









}
}
