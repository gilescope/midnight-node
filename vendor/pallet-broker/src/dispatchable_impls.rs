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

use core::cmp;

use super::*;
use frame_support::{
	pallet_prelude::*,
	traits::{fungible::Mutate, tokens::Preservation::Expendable, DefensiveResult},
};
use sp_arithmetic::traits::{CheckedDiv, Saturating, Zero};
use sp_runtime::traits::{BlockNumberProvider, Convert};
use CompletionStatus::{Complete, Partial};

impl<T: Config> Pallet<T> {
	pub(crate) fn do_configure(config: ConfigRecordOf<T>) -> DispatchResult { unreachable!() 



}

	pub(crate) fn do_request_core_count(core_count: CoreIndex) -> DispatchResult { unreachable!() 



}

	pub(crate) fn do_notify_core_count(core_count: CoreIndex) -> DispatchResult { unreachable!() 


}

	pub(crate) fn do_reserve(workload: Schedule) -> DispatchResult { unreachable!() 






}

	pub(crate) fn do_unreserve(index: u32) -> DispatchResult { unreachable!() 






}

	pub(crate) fn do_force_reserve(workload: Schedule, core: CoreIndex) -> DispatchResult { unreachable!() 




















}

	pub(crate) fn do_set_lease(task: TaskId, until: Timeslice) -> DispatchResult { unreachable!() 







}

	pub(crate) fn do_remove_lease(task: TaskId) -> DispatchResult { unreachable!() 






}

	pub(crate) fn do_start_sales(
		end_price: BalanceOf<T>,
		extra_cores: CoreIndex,
	) -> DispatchResult { unreachable!() 




































}

	pub(crate) fn do_purchase(
		who: T::AccountId,
		price_limit: BalanceOf<T>,
	) -> Result<RegionId, DispatchError> { unreachable!() 























}

	/// Must be called on a core in `PotentialRenewals` whose value is a timeslice equal to the
	/// current sale status's `region_end`.
	pub(crate) fn do_renew(who: T::AccountId, core: CoreIndex) -> Result<CoreIndex, DispatchError> { unreachable!() 















































}

	pub(crate) fn do_transfer(
		region_id: RegionId,
		maybe_check_owner: Option<T::AccountId>,
		new_owner: T::AccountId,
	) -> Result<(), Error<T>> { unreachable!() 


















}

	pub(crate) fn do_partition(
		region_id: RegionId,
		maybe_check_owner: Option<T::AccountId>,
		pivot_offset: Timeslice,
	) -> Result<(RegionId, RegionId), Error<T>> { unreachable!() 

























}

	pub(crate) fn do_interlace(
		region_id: RegionId,
		maybe_check_owner: Option<T::AccountId>,
		pivot: CoreMask,
	) -> Result<(RegionId, RegionId), Error<T>> { unreachable!() 



























}

	pub(crate) fn do_assign(
		region_id: RegionId,
		maybe_check_owner: Option<T::AccountId>,
		target: TaskId,
		finality: Finality,
	) -> Result<(), Error<T>> { unreachable!() 























































}

	pub(crate) fn do_remove_assignment(region_id: RegionId) -> DispatchResult { unreachable!() 





}

	pub(crate) fn do_pool(
		region_id: RegionId,
		maybe_check_owner: Option<T::AccountId>,
		payee: T::AccountId,
		finality: Finality,
	) -> Result<(), Error<T>> { unreachable!() 



















}

	pub(crate) fn do_claim_revenue(
		mut region: RegionId,
		max_timeslices: Timeslice,
	) -> DispatchResult { unreachable!() 















































}

	pub(crate) fn do_purchase_credit(
		who: T::AccountId,
		amount: BalanceOf<T>,
		beneficiary: RelayAccountIdOf<T>,
	) -> DispatchResult { unreachable!() 






}

	pub(crate) fn do_drop_region(region_id: RegionId) -> DispatchResult { unreachable!() 








}

	pub(crate) fn do_drop_contribution(region_id: RegionId) -> DispatchResult { unreachable!() 












}

	pub(crate) fn do_drop_history(when: Timeslice) -> DispatchResult { unreachable!() 













}

	pub(crate) fn do_drop_renewal(core: CoreIndex, when: Timeslice) -> DispatchResult { unreachable!() 







}

	pub(crate) fn do_notify_revenue(revenue: OnDemandRevenueRecordOf<T>) -> DispatchResult { unreachable!() 


}

	pub(crate) fn do_swap_leases(id: TaskId, other: TaskId) -> DispatchResult { unreachable!() 














}

	pub(crate) fn do_enable_auto_renew(
		sovereign_account: T::AccountId,
		core: CoreIndex,
		task: TaskId,
		workload_end_hint: Option<Timeslice>,
	) -> DispatchResult { unreachable!() 










































}

	pub(crate) fn do_disable_auto_renew(core: CoreIndex, task: TaskId) -> DispatchResult { unreachable!() 

















}

	pub(crate) fn do_remove_potential_renewal(core: CoreIndex, when: Timeslice) -> DispatchResult { unreachable!() 







}

	pub(crate) fn ensure_cores_for_sale(
		status: &StatusRecord,
		sale: &SaleInfoRecordOf<T>,
	) -> Result<(), DispatchError> { unreachable!() 




}

	/// If there is an ongoing sale returns the current price of a core.
	pub fn current_price() -> Result<BalanceOf<T>, DispatchError> { unreachable!() 







}
}
