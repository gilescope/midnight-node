// This file is part of Substrate.

// Copyright (C) Parity Technologies (UK) Ltd.
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! [`ExtrinsicQueue`] is a queue for extrinsics received from the mixnet. These extrinsics are
//! explicitly delayed by a random amount, to decorrelate the times at which they are received from
//! the times at which they are broadcast to peers.

use mixnet::reply_manager::ReplyContext;
use std::{cmp::Ordering, collections::BinaryHeap, time::Instant};

/// An extrinsic that should be submitted to the transaction pool after `deadline`. `Eq` and `Ord`
/// are implemented for this to support use in `BinaryHeap`s. Only `deadline` is compared.
struct DelayedExtrinsic<E> {
	/// When the extrinsic should actually be submitted to the pool.
	deadline: Instant,
	extrinsic: E,
	reply_context: ReplyContext,
}

impl<E> PartialEq for DelayedExtrinsic<E> {
	fn eq(&self, other: &Self) -> bool { unreachable!() 

}
}

impl<E> Eq for DelayedExtrinsic<E> {}

impl<E> PartialOrd for DelayedExtrinsic<E> {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> { unreachable!() 

}
}

impl<E> Ord for DelayedExtrinsic<E> {
	fn cmp(&self, other: &Self) -> Ordering { unreachable!() 


}
}

pub struct ExtrinsicQueue<E> {
	capacity: usize,
	queue: BinaryHeap<DelayedExtrinsic<E>>,
	next_deadline_changed: bool,
}

impl<E> ExtrinsicQueue<E> {
	pub fn new(capacity: usize) -> Self { unreachable!() 

}

	pub fn next_deadline(&self) -> Option<Instant> { unreachable!() 

}

	pub fn next_deadline_changed(&mut self) -> bool { unreachable!() 



}

	pub fn has_space(&self) -> bool { unreachable!() 

}

	pub fn insert(&mut self, deadline: Instant, extrinsic: E, reply_context: ReplyContext) { unreachable!() 






}

	pub fn pop(&mut self) -> Option<(E, ReplyContext)> { unreachable!() 


}
}
