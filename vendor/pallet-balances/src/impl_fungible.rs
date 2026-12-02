// This file is part of Substrate.

// Copyright (C) Parity Technologies (UK) Ltd.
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

//! Implementation of `fungible` traits for Balances pallet.
use super::*;
use frame_support::traits::{
	tokens::{
		Fortitude,
		Preservation::{self, Preserve, Protect},
		Provenance::{self, Minted},
	},
	AccountTouch,
};

impl<T: Config<I>, I: 'static> fungible::Inspect<T::AccountId> for Pallet<T, I> {
	type Balance = T::Balance;

	fn total_issuance() -> Self::Balance { unreachable!() 

}
	fn active_issuance() -> Self::Balance { unreachable!() 

}
	fn minimum_balance() -> Self::Balance { unreachable!() 

}
	fn total_balance(who: &T::AccountId) -> Self::Balance { unreachable!() 

}
	fn balance(who: &T::AccountId) -> Self::Balance { unreachable!() 

}
	fn reducible_balance(
		who: &T::AccountId,
		preservation: Preservation,
		force: Fortitude,
	) -> Self::Balance { unreachable!() 





















}
	fn can_deposit(
		who: &T::AccountId,
		amount: Self::Balance,
		provenance: Provenance,
	) -> DepositConsequence { unreachable!() 
























}
	fn can_withdraw(
		who: &T::AccountId,
		amount: Self::Balance,
	) -> WithdrawConsequence<Self::Balance> { unreachable!() 










































}
}

impl<T: Config<I>, I: 'static> fungible::Unbalanced<T::AccountId> for Pallet<T, I> {
	fn handle_dust(dust: fungible::Dust<T::AccountId, Self>) { unreachable!() 

}
	fn write_balance(
		who: &T::AccountId,
		amount: Self::Balance,
	) -> Result<Option<Self::Balance>, DispatchError> { unreachable!() 












}

	fn set_total_issuance(amount: Self::Balance) { unreachable!() 

}

	fn deactivate(amount: Self::Balance) { unreachable!() 




}

	fn reactivate(amount: Self::Balance) { unreachable!() 

}
}

impl<T: Config<I>, I: 'static> fungible::Mutate<T::AccountId> for Pallet<T, I> {
	fn done_mint_into(who: &T::AccountId, amount: Self::Balance) { unreachable!() 

}
	fn done_burn_from(who: &T::AccountId, amount: Self::Balance) { unreachable!() 

}
	fn done_shelve(who: &T::AccountId, amount: Self::Balance) { unreachable!() 

}
	fn done_restore(who: &T::AccountId, amount: Self::Balance) { unreachable!() 

}
	fn done_transfer(source: &T::AccountId, dest: &T::AccountId, amount: Self::Balance) { unreachable!() 





}
}

impl<T: Config<I>, I: 'static> fungible::MutateHold<T::AccountId> for Pallet<T, I> {
	fn done_hold(reason: &Self::Reason, who: &T::AccountId, amount: Self::Balance) { unreachable!() 

}
	fn done_release(reason: &Self::Reason, who: &T::AccountId, amount: Self::Balance) { unreachable!() 

}
	fn done_burn_held(reason: &Self::Reason, who: &T::AccountId, amount: Self::Balance) { unreachable!() 





}
	fn done_transfer_on_hold(
		reason: &Self::Reason,
		source: &T::AccountId,
		dest: &T::AccountId,
		amount: Self::Balance,
	) { unreachable!() 







}
	fn done_transfer_and_hold(
		reason: &Self::Reason,
		source: &T::AccountId,
		dest: &T::AccountId,
		transferred: Self::Balance,
	) { unreachable!() 






}
}

impl<T: Config<I>, I: 'static> fungible::InspectHold<T::AccountId> for Pallet<T, I> {
	type Reason = T::RuntimeHoldReason;

	fn total_balance_on_hold(who: &T::AccountId) -> T::Balance { unreachable!() 

}
	fn reducible_total_balance_on_hold(who: &T::AccountId, force: Fortitude) -> Self::Balance { unreachable!() 










}
	fn balance_on_hold(reason: &Self::Reason, who: &T::AccountId) -> T::Balance { unreachable!() 




}
	fn hold_available(reason: &Self::Reason, who: &T::AccountId) -> bool { unreachable!() 








}
}

impl<T: Config<I>, I: 'static> fungible::UnbalancedHold<T::AccountId> for Pallet<T, I> {
	fn set_balance_on_hold(
		reason: &Self::Reason,
		who: &T::AccountId,
		amount: Self::Balance,
	) -> DispatchResult { unreachable!() 



































}
}

impl<T: Config<I>, I: 'static> fungible::InspectFreeze<T::AccountId> for Pallet<T, I> {
	type Id = T::FreezeIdentifier;

	fn balance_frozen(id: &Self::Id, who: &T::AccountId) -> Self::Balance { unreachable!() 


}

	fn can_freeze(id: &Self::Id, who: &T::AccountId) -> bool { unreachable!() 


}
}

impl<T: Config<I>, I: 'static> fungible::MutateFreeze<T::AccountId> for Pallet<T, I> {
	fn set_freeze(id: &Self::Id, who: &T::AccountId, amount: Self::Balance) -> DispatchResult { unreachable!() 












}

	fn extend_freeze(id: &Self::Id, who: &T::AccountId, amount: Self::Balance) -> DispatchResult { unreachable!() 












}

	fn thaw(id: &Self::Id, who: &T::AccountId) -> DispatchResult { unreachable!() 



}
}

impl<T: Config<I>, I: 'static> fungible::Balanced<T::AccountId> for Pallet<T, I> {
	type OnDropCredit = NegativeImbalance<T, I>;
	type OnDropDebt = PositiveImbalance<T, I>;

	fn done_deposit(who: &T::AccountId, amount: Self::Balance) { unreachable!() 

}
	fn done_withdraw(who: &T::AccountId, amount: Self::Balance) { unreachable!() 

}
	fn done_issue(amount: Self::Balance) { unreachable!() 



}
	fn done_rescind(amount: Self::Balance) { unreachable!() 

}
}

impl<T: Config<I>, I: 'static> fungible::BalancedHold<T::AccountId> for Pallet<T, I> {}

impl<T: Config<I>, I: 'static>
	fungible::hold::DoneSlash<T::RuntimeHoldReason, T::AccountId, T::Balance> for Pallet<T, I>
{
	fn done_slash(reason: &T::RuntimeHoldReason, who: &T::AccountId, amount: T::Balance) { unreachable!() 

}
}

impl<T: Config<I>, I: 'static> AccountTouch<(), T::AccountId> for Pallet<T, I> {
	type Balance = T::Balance;
	fn deposit_required(_: ()) -> Self::Balance { unreachable!() 

}
	fn should_touch(_: (), _: &T::AccountId) -> bool { unreachable!() 

}
	fn touch(_: (), _: &T::AccountId, _: &T::AccountId) -> DispatchResult { unreachable!() 

}
}
