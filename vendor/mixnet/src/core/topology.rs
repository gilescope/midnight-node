// Copyright 2022 Parity Technologies (UK) Ltd.
//
// Permission is hereby granted, free of charge, to any person obtaining a
// copy of this software and associated documentation files (the "Software"),
// to deal in the Software without restriction, including without limitation
// the rights to use, copy, modify, merge, publish, distribute, sublicense,
// and/or sell copies of the Software, and to permit persons to whom the
// Software is furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
// OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
// DEALINGS IN THE SOFTWARE.

//! Mixnet topology. A new [`Topology`] is created for every session.

use super::sphinx::{
	KxPublic, MixnodeIndex, PeerId, RawMixnodeIndex, Target, MAX_HOPS, MAX_MIXNODE_INDEX,
};
use arrayvec::ArrayVec;
use either::Either;
use rand::{seq::SliceRandom, CryptoRng, Rng};
use std::{
	cmp::{max, min},
	fmt,
};

/// Per-mixnode data.
#[derive(Clone)]
pub struct Mixnode<X> {
	/// Key-exchange public key for the mixnode.
	pub kx_public: KxPublic,
	/// Peer ID for the mixnode.
	pub peer_id: PeerId,
	/// Extra data; for use by the crate user.
	pub extra: X,
}

enum LocalNode {
	/// The local node is a mixnode, with the specified index.
	Mixnode(MixnodeIndex),
	/// The local node is not a mixnode. It should attempt to connect to the specified gateway
	/// mixnodes.
	NonMixnode(Vec<MixnodeIndex>),
}

/// Topology error.
#[derive(Debug, thiserror::Error)]
pub enum TopologyErr {
	/// An out-of-range mixnode index was encountered.
	#[error("Bad mixnode index ({0})")]
	BadMixnodeIndex(MixnodeIndex),
	/// There aren't enough mixnodes.
	#[error("Too few mixnodes; this should have been caught earlier")]
	TooFewMixnodes,
	/// The local node has not managed to connect to any gateway mixnodes.
	#[error("The local node has not managed to connect to any gateway mixnodes")]
	NoConnectedGatewayMixnodes,
}

pub struct Topology<X> {
	mixnodes: Vec<Mixnode<X>>,
	local_kx_public: KxPublic,
	local_node: LocalNode,
}

impl<X> Topology<X> {
	/// `mixnodes` must be no longer than [`MAX_MIXNODE_INDEX + 1`](MAX_MIXNODE_INDEX).
	pub fn new(
		rng: &mut impl Rng,
		mixnodes: Vec<Mixnode<X>>,
		local_kx_public: &KxPublic,
		num_gateway_mixnodes: u32,
	) -> Self { unreachable!() 












































}

	pub fn is_mixnode(&self) -> bool { unreachable!() 

}

	pub fn reserved_peers(&self) -> impl Iterator<Item = &Mixnode<X>> {
		let indices = match &self.local_node {
			LocalNode::Mixnode(local_index) => Either::Left({
				// Connect to all other mixnodes (ie exclude the local node)
				let num = self.mixnodes.len() as RawMixnodeIndex;
				(0..local_index.get()).chain((local_index.get() + 1)..num)
			}),
			LocalNode::NonMixnode(gateway_indices) =>
				Either::Right(gateway_indices.iter().map(|index| index.get())),
		};
		indices.map(|index| &self.mixnodes[index as usize])
	}

	pub fn mixnode_index_to_peer_id(&self, index: MixnodeIndex) -> Result<PeerId, TopologyErr> { unreachable!() 




}

	pub fn target_to_peer_id(&self, target: &Target) -> Result<PeerId, TopologyErr> { unreachable!() 




}
}

impl<X> fmt::Display for Topology<X> {
	fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { unreachable!() 














}
}

/// A trait for querying the peer ID and connectivity of the local node.
pub trait NetworkStatus {
	/// Returns the peer ID of the local node.
	fn local_peer_id(&self) -> PeerId;
	/// Returns `true` iff the local node is currently connected to the specified peer.
	fn is_connected(&self, peer_id: &PeerId) -> bool;
}

const MAX_CONNECTED_GATEWAY_INDICES: usize = 5;

pub enum RouteKind {
	/// Route begins at the local node and ends at the specified mixnode.
	ToMixnode(MixnodeIndex),
	/// Route begins at the specified mixnode and ends at the local node.
	FromMixnode(MixnodeIndex),
	/// Route begins and ends at the local node.
	Loop,
}

struct UsedIndices(ArrayVec<MixnodeIndex, { MAX_HOPS + 1 }>);

impl UsedIndices {
	fn new() -> Self { unreachable!() 

}

	fn insert(&mut self, index: MixnodeIndex) { unreachable!() 







}

	fn iter(&self) -> impl ExactSizeIterator<Item = MixnodeIndex> + '_ {
		self.0.iter().copied()
	}

	fn as_option(&self) -> Option<MixnodeIndex> { unreachable!() 


}
}

pub struct RouteGenerator<'topology, X> {
	topology: &'topology Topology<X>,
	local_peer_id: PeerId,
	/// Always empty if the local node is a mixnode. Otherwise, the subset of the gateway mixnodes
	/// from the topology that are currently connected.
	connected_gateway_indices: ArrayVec<MixnodeIndex, MAX_CONNECTED_GATEWAY_INDICES>,
}

impl<'topology, X> RouteGenerator<'topology, X> {
	pub fn new(topology: &'topology Topology<X>, ns: &dyn NetworkStatus) -> Self { unreachable!() 

















}

	pub fn topology(&self) -> &'topology Topology<X> { unreachable!() 

}

	/// Choose a random mixnode and return its index. Exclude mixnodes with indices in
	/// `exclude_indices` from consideration. `exclude_indices` must be sorted and must not contain
	/// duplicate or invalid indices.
	fn choose_mixnode_index(
		&self,
		rng: &mut (impl Rng + CryptoRng),
		exclude_indices: impl ExactSizeIterator<Item = MixnodeIndex>,
	) -> Result<MixnodeIndex, TopologyErr> { unreachable!() 





















}

	/// Choose a random mixnode to send a message to and return its index.
	pub fn choose_destination_index(
		&self,
		rng: &mut (impl Rng + CryptoRng),
	) -> Result<MixnodeIndex, TopologyErr> { unreachable!() 











}

	fn choose_connected_gateway_index(
		&self,
		rng: &mut (impl Rng + CryptoRng),
		try_exclude_index: Option<MixnodeIndex>,
	) -> Result<MixnodeIndex, TopologyErr> { unreachable!() 

















}

	/// Generate a route through the mixnet. Returns the mixnode index of the first hop. The route
	/// may contain more hops than `num_hops` if this is necessary.
	pub fn gen_route(
		&self,
		targets: &mut ArrayVec<Target, { MAX_HOPS - 1 }>,
		their_kx_publics: &mut ArrayVec<KxPublic, MAX_HOPS>,
		rng: &mut (impl Rng + CryptoRng),
		kind: RouteKind,
		num_hops: usize,
	) -> Result<MixnodeIndex, TopologyErr> { unreachable!() 













































































































}
}
