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

use core::marker::PhantomData;
use futures::{stream::FusedStream, Stream, StreamExt};
use log::{debug, warn};
use sc_client_api::{BlockBackend, BlockchainEvents, FinalityNotifications};
use sp_core::H256;
use sp_runtime::traits::{BlakeTwo256, Block, Hash, Header, NumberFor, Saturating, Zero};
use std::{
	collections::{hash_map::Entry, HashMap, VecDeque},
	pin::Pin,
	sync::Arc,
	task::{Context, Poll},
};

/// Log target for this file.
const LOG_TARGET: &str = "sub-libp2p::ipfs";

/// Multihash wiith allocated size of 32 bytes for hash value.
type Multihash = cid::multihash::Multihash<32>;

/// A change to the blocks available from a [`BlockProvider`].
pub enum Change {
	/// The block with the given hash is now available.
	Added(Multihash),
	/// The block with the given hash is no longer available.
	Removed(Multihash),
}

/// Provides blocks to be served over IPFS. Requires `Send` and `Sync` so we can write `Arc<dyn
/// BlockProvider>` instead of `Arc<dyn BlockProvider + Send + Sync>`.
pub trait BlockProvider: Send + Sync {
	/// Returns `true` if we have the block with the given hash.
	fn have(&self, multihash: &Multihash) -> bool;

	/// Returns the block with the given hash if possible, otherwise returns `None`.
	fn get(&self, multihash: &Multihash) -> Option<Vec<u8>>;

	/// Returns a stream of changes to the available blocks. All blocks which are available at the
	/// point of calling will be reported as additions. Note that the stream may not be perfectly
	/// synchronised with [`have`](Self::have)/[`get`](Self::get).
	fn changes(&self) -> Pin<Box<dyn Stream<Item = Change> + Send>>;
}

/// Implemented for hasher types such as [`BlakeTwo256`], providing the corresponding Multihash
/// code.
trait HasMultihashCode {
	/// The Multihash code for the hasher.
	const MULTIHASH_CODE: u64;
}

impl HasMultihashCode for BlakeTwo256 {
	const MULTIHASH_CODE: u64 = 0xb220;
}

fn try_from_multihash<H: Hash + HasMultihashCode>(multihash: &Multihash) -> Option<H::Output> { unreachable!() 











}

fn to_multihash<H: Hash + HasMultihashCode>(hash: &H::Output) -> Multihash { unreachable!() 

}

/// A block containing indexed transactions.
struct IndexedBlock<B: Block> {
	number: NumberFor<B>,
	/// BLAKE2b-256 hashes of the indexed transactions.
	// TODO: index transactions using multihash and not bare hash value, and use `Multihash`
	// here instead of `H256` interpreted as BLAKE2b-256.
	transaction_hashes: Vec<H256>,
}

struct IndexedTransactionChanges<B: Block, C> {
	client: Arc<C>,
	/// Number of finalized blocks kept by the client.
	num_blocks_kept: u32,
	finality_notifications: FinalityNotifications<B>,
	/// The number of the last finalized block, _plus one_.
	finalized_to: NumberFor<B>,
	/// Finalized blocks with indexed transactions. Old blocks are at the front, new blocks at the
	/// back. Transaction hashes and blocks are popped as they are reported as removed.
	blocks: VecDeque<IndexedBlock<B>>,
	/// The number of the last fetched block, _plus one_. Blocks are added to
	/// [`blocks`](Self::blocks) as they are fetched, but only if they contain indexed
	/// transactions.
	fetched_to: NumberFor<B>,
	/// The number of indexed transactions in the last fetched block which have been handled, or
	/// `None` if all have been handled. Additional blocks will not be fetched if this is `Some`.
	added_to: Option<usize>,
	/// The BLAKE2b-256 hashes of all available transactions are present in this map. The `u32` is
	/// the number of transactions with the hash, minus one. This is used to deduplicate
	/// added/removed reports.
	extra_refs: HashMap<H256, u32>,
}

impl<B, C> IndexedTransactionChanges<B, C>
where
	B: Block,
	C: BlockchainEvents<B>,
{
	fn new(client: Arc<C>, num_blocks_kept: u32) -> Self { unreachable!() 











}
}

impl<B: Block, C> Unpin for IndexedTransactionChanges<B, C> {}

impl<B, C> Stream for IndexedTransactionChanges<B, C>
where
	B: Block,
	C: BlockBackend<B>,
{
	type Item = Change;

	fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> { unreachable!() 









































































































}
}

/// Implements [`BlockProvider`], providing access to indexed transactions in the wrapped client.
/// Note that it isn't possible to just implement [`BlockProvider`] on types implementing
/// [`BlockBackend`] because `BlockBackend` is generic over the (chain) block type.
pub struct IndexedTransactions<B, C> {
	client: Arc<C>,
	num_blocks_kept: u32,
	phantom: PhantomData<B>,
}

impl<B, C> IndexedTransactions<B, C> {
	/// Create a new `IndexedTransactions` wrapper over the given client. The client is assumed to
	/// keep `num_blocks_kept` finalized blocks.
	pub fn new(client: Arc<C>, num_blocks_kept: u32) -> Self { unreachable!() 

}
}

impl<B, C> BlockProvider for IndexedTransactions<B, C>
where
	B: Block,
	C: BlockchainEvents<B> + BlockBackend<B> + Send + Sync + 'static,
{
	fn have(&self, multihash: &Multihash) -> bool { unreachable!() 








}

	fn get(&self, multihash: &Multihash) -> Option<Vec<u8>> { unreachable!() 








}

	fn changes(&self) -> Pin<Box<dyn Stream<Item = Change> + Send>> { unreachable!() 

}
}
