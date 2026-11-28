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

//! Inbound downward message queue types.

use super::*;

use frame_support::traits::DefensiveSaturating;

pub const LAZY_DELETE_MAX_PAGES: u32 = 3;

/// Interface to modify
pub struct InboundDownwardQueue<T>(pub core::marker::PhantomData<T>);
impl<T: Config> InboundDownwardQueue<T> {
	/// Metadata of the given para message queue.
	pub fn meta(para: ParaId) -> Option<InboundDownwardQueueMeta> { unreachable!() 

}

	/// Length of a queue or `None` if not exists.
	pub fn len(para: ParaId) -> Option<u64> { unreachable!() 









}

	/// Append the message at the end of the queue and return the appended message.
	pub fn push_back(
		para: ParaId,
		msg: DownwardMessage,
	) -> Result<InboundDownwardMessage<BlockNumberFor<T>>, ()> { unreachable!() 




}

	pub fn push_back_inbound(
		para: ParaId,
		inbound: &InboundDownwardMessage<BlockNumberFor<T>>,
	) -> Result<(), ()> { unreachable!() 







}

	/// Append a [`InboundDownwardMessage`].
	pub fn push_back_inbound_v1(
		para: ParaId,
		inbound: &InboundDownwardMessage<BlockNumberFor<T>>,
	) -> Result<(), ()> { unreachable!() 









}

	/// Create a new metadata for a new queue.
	///
	/// This must be used over plain construction since a lazy deletion could still be ongoing.
	fn new_meta(para: ParaId) -> InboundDownwardQueueMeta { unreachable!() 





}

	/// Try to remove the next message from the front of the queue.
	#[cfg(test)]
	pub fn pop_front(para: ParaId) -> Option<InboundDownwardMessage<BlockNumberFor<T>>> {
		// v1 else v0
		let Some(mut meta) = Self::meta(para) else {
			return Self::pop_front_v0(para);
		};

		let front = DownwardMessageQueuePages::<T>::take(para, meta.first_full)?;
		meta.first_full = meta.first_full.checked_add(1)?;
		DownwardMessageQueueMeta::<T>::insert(para, meta);

		Some(front)
	}

	pub fn pop_front_v0(para: ParaId) -> Option<InboundDownwardMessage<BlockNumberFor<T>>> { unreachable!() 














}

	/// Peek at the first message in the queue without removing it.
	pub fn peek_front(para: ParaId) -> Option<InboundDownwardMessage<BlockNumberFor<T>>> { unreachable!() 






}

	pub fn drop_front_n(para: ParaId, mut n: u64) -> Option<u64> { unreachable!() 










}

	/// Drop first `n` messages from the queue.
	///
	/// Returns the number of messages dropped or `None` if the queue does not exist.
	fn drop_front_n_v1(para: ParaId, n: u64) -> Option<u64> { unreachable!() 












}

	fn drop_front_n_v0(para: ParaId, n: u64) -> Option<u64> { unreachable!() 















}

	/// Try to delete all messages at once and schedule lazy deletion if not possible.
	pub fn delete_all(para: ParaId) { unreachable!() 
























}

	/// Progressive lazy deletion tick of old messages.
	pub fn lazy_delete_some(weight_meter: &mut WeightMeter) { unreachable!() 






















}

	/// DO NOT CALL IN CONSENSUS. Inspect all messages in the queue.
	pub fn peek_all_do_not_call_in_consensus(
		para: ParaId,
	) -> Vec<InboundDownwardMessage<BlockNumberFor<T>>> { unreachable!() 














}

	/// Run integrity checks for testing.
	///
	/// Invariants:
	/// - For every meta `{first_full, first_free}`: `first_full <= first_free`.
	/// - For every lazy-delete `(first, last)`: `first <= last`.
	/// - Every page `(para, idx)` in storage is covered by *either* the para's meta range
	///   `[first_full, first_free)` *or* its lazy-delete range `[first, last)`. Anything else is an
	///   orphan.
	/// - No v0 entry is present but empty: drained queues must be removed, not left as `[]`.
	#[cfg(any(feature = "std", feature = "try-runtime"))]
	pub fn try_state() { unreachable!() 



































}
}
