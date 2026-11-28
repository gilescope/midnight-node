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

//! Provides [`ParachainBlockData`] and its historical versions.

use crate::SchedulingProof;
use alloc::vec::Vec;
use codec::{Decode, Encode};
use sp_runtime::traits::Block as BlockT;
use sp_trie::CompactProof;

/// Special prefix used by [`ParachainBlockData`] from version 1 and upwards to distinguish from the
/// unversioned legacy/v0 version.
const VERSIONED_PARACHAIN_BLOCK_DATA_PREFIX: &[u8] = b"VERSIONEDPBD";

// Struct which allows prepending bytes after reading from an input.
pub(crate) struct PrependBytesInput<'a, I> {
	prepend: &'a [u8],
	read: usize,
	inner: &'a mut I,
}

impl<'a, I: codec::Input> codec::Input for PrependBytesInput<'a, I> {
	fn remaining_len(&mut self) -> Result<Option<usize>, codec::Error> { unreachable!() 


}

	fn read(&mut self, into: &mut [u8]) -> Result<(), codec::Error> { unreachable!() 





















}
}

/// The parachain block that is created by a collator.
///
/// This is send as PoV (proof of validity block) to the relay-chain validators. There it will be
/// passed to the parachain validation Wasm blob to be validated.
#[derive(Clone)]
pub enum ParachainBlockData<Block> {
	V0 {
		block: [Block; 1],
		proof: CompactProof,
	},
	V1 {
		blocks: Vec<Block>,
		proof: CompactProof,
	},
	/// V2 adds scheduling proof for V3 candidates.
	V2 {
		blocks: Vec<Block>,
		proof: CompactProof,
		scheduling_proof: SchedulingProof,
	},
}

impl<Block: Encode> Encode for ParachainBlockData<Block> {
	fn encode(&self) -> Vec<u8> { unreachable!() 


















}
}

impl<Block: Decode> Decode for ParachainBlockData<Block> {
	fn decode<I: codec::Input>(input: &mut I) -> Result<Self, codec::Error> { unreachable!() 



























}
}

impl<Block> ParachainBlockData<Block> {
	/// Creates a new instance of `Self`.
	pub fn new(
		blocks: Vec<Block>,
		proof: CompactProof,
		scheduling_proof: Option<SchedulingProof>,
	) -> Self { unreachable!() 




}

	/// Returns references to the stored blocks.
	pub fn blocks(&self) -> &[Block] { unreachable!() 





}

	/// Returns mutable references to the stored blocks.
	pub fn blocks_mut(&mut self) -> &mut [Block] { unreachable!() 





}

	/// Returns the stored blocks.
	pub fn into_blocks(self) -> Vec<Block> { unreachable!() 





}

	/// Returns a reference to the stored proof.
	pub fn proof(&self) -> &CompactProof { unreachable!() 





}

	/// Deconstruct into the inner parts.
	pub fn into_inner(self) -> (Vec<Block>, CompactProof) { unreachable!() 





}

	/// Returns the scheduling proof if this is a V2 POV.
	pub fn scheduling_proof(&self) -> Option<&crate::SchedulingProof> { unreachable!() 




}
}

impl<Block: BlockT> ParachainBlockData<Block> {
	/// Log the size of the individual components (header, extrinsics, storage proof) as info.
	pub fn log_size_info(&self) { unreachable!() 







}

	/// Converts into [`ParachainBlockData::V0`].
	///
	/// Returns `None` if there is not exactly one block.
	pub fn as_v0(&self) -> Option<Self> { unreachable!() 





















}
}

#[cfg(test)]
mod tests {
	use super::*;
	use sp_runtime::testing::*;

	#[derive(codec::Encode, codec::Decode, Clone, PartialEq, Debug)]
	struct ParachainBlockDataV0<B: BlockT> {
		/// The header of the parachain block.
		pub header: B::Header,
		/// The extrinsics of the parachain block.
		pub extrinsics: alloc::vec::Vec<B::Extrinsic>,
		/// The data that is required to emulate the storage accesses executed by all extrinsics.
		pub storage_proof: sp_trie::CompactProof,
	}

	type TestExtrinsic = TestXt<MockCallU64, ()>;
	type TestBlock = Block<TestExtrinsic>;

	#[test]
	fn decoding_encoding_v0_works() {
		let v0 = ParachainBlockDataV0::<TestBlock> {
			header: Header::new_from_number(10),
			extrinsics: vec![
				TestExtrinsic::new_bare(MockCallU64(10)),
				TestExtrinsic::new_bare(MockCallU64(100)),
			],
			storage_proof: CompactProof { encoded_nodes: vec![vec![10u8; 200], vec![20u8; 30]] },
		};

		let encoded = v0.encode();
		let decoded = ParachainBlockData::<TestBlock>::decode(&mut &encoded[..]).unwrap();

		match &decoded {
			ParachainBlockData::V0 { block, proof } => {
				assert_eq!(v0.header, block[0].header);
				assert_eq!(v0.extrinsics, block[0].extrinsics);
				assert_eq!(&v0.storage_proof, proof);
			},
			_ => panic!("Invalid decoding"),
		}

		let encoded = decoded.as_v0().unwrap().encode();

		let decoded = ParachainBlockDataV0::<TestBlock>::decode(&mut &encoded[..]).unwrap();
		assert_eq!(decoded, v0);
	}

	#[test]
	fn decoding_encoding_v1_works() {
		let v1 = ParachainBlockData::<TestBlock>::V1 {
			blocks: vec![TestBlock::new(
				Header::new_from_number(10),
				vec![
					TestExtrinsic::new_bare(MockCallU64(10)),
					TestExtrinsic::new_bare(MockCallU64(100)),
				],
			)],
			proof: CompactProof { encoded_nodes: vec![vec![10u8; 200], vec![20u8; 30]] },
		};

		let encoded = v1.encode();
		let decoded = ParachainBlockData::<TestBlock>::decode(&mut &encoded[..]).unwrap();

		assert_eq!(v1.blocks(), decoded.blocks());
		assert_eq!(v1.proof(), decoded.proof());
	}

	// Helper to create a relay chain header for tests
	fn make_relay_header(number: u32) -> polkadot_primitives::Header {
		use sp_runtime::traits::Header as _;
		polkadot_primitives::Header::new(
			number,
			polkadot_core_primitives::Hash::repeat_byte(1),
			polkadot_core_primitives::Hash::repeat_byte(2),
			polkadot_core_primitives::Hash::repeat_byte(3),
			Default::default(),
		)
	}

	#[test]
	fn decoding_encoding_v2_works() {
		let scheduling_proof = crate::SchedulingProof {
			header_chain: vec![make_relay_header(5)],
			internal_scheduling_parent_header: make_relay_header(4),
			signed_scheduling_info: None,
		};

		let v2 = ParachainBlockData::<TestBlock>::V2 {
			blocks: vec![TestBlock::new(
				Header::new_from_number(10),
				vec![
					TestExtrinsic::new_bare(MockCallU64(10)),
					TestExtrinsic::new_bare(MockCallU64(100)),
				],
			)],
			proof: CompactProof { encoded_nodes: vec![vec![10u8; 200], vec![20u8; 30]] },
			scheduling_proof: scheduling_proof.clone(),
		};

		let encoded = v2.encode();
		let decoded = ParachainBlockData::<TestBlock>::decode(&mut &encoded[..]).unwrap();

		assert_eq!(v2.blocks(), decoded.blocks());
		assert_eq!(v2.proof(), decoded.proof());
		assert_eq!(v2.scheduling_proof(), decoded.scheduling_proof());

		// Verify scheduling_proof accessor works
		assert!(decoded.scheduling_proof().is_some());
		assert_eq!(decoded.scheduling_proof().unwrap().header_chain.len(), 1);
	}

	#[test]
	fn v2_scheduling_proof_accessor_returns_none_for_v0_v1() {
		// V0 should return None for scheduling_proof
		let v0 = ParachainBlockData::<TestBlock>::V0 {
			block: [TestBlock::new(Header::new_from_number(1), vec![])],
			proof: CompactProof { encoded_nodes: vec![] },
		};
		assert!(v0.scheduling_proof().is_none());

		// V1 should return None for scheduling_proof
		let v1 = ParachainBlockData::<TestBlock>::V1 {
			blocks: vec![TestBlock::new(Header::new_from_number(1), vec![])],
			proof: CompactProof { encoded_nodes: vec![] },
		};
		assert!(v1.scheduling_proof().is_none());
	}

	#[test]
	fn v2_into_inner_drops_scheduling_proof() {
		let scheduling_proof = crate::SchedulingProof {
			header_chain: vec![make_relay_header(5)],
			internal_scheduling_parent_header: make_relay_header(4),
			signed_scheduling_info: None,
		};

		let v2 = ParachainBlockData::<TestBlock>::V2 {
			blocks: vec![TestBlock::new(Header::new_from_number(10), vec![])],
			proof: CompactProof { encoded_nodes: vec![vec![1u8; 10]] },
			scheduling_proof,
		};

		let (blocks, proof) = v2.into_inner();
		assert_eq!(blocks.len(), 1);
		assert_eq!(proof.encoded_nodes.len(), 1);
	}

	#[test]
	fn v2_as_v0_works_with_single_block() {
		let scheduling_proof = crate::SchedulingProof {
			header_chain: vec![make_relay_header(5)],
			internal_scheduling_parent_header: make_relay_header(4),
			signed_scheduling_info: None,
		};

		// V2 with single block can be converted to V0
		let v2_single = ParachainBlockData::<TestBlock>::V2 {
			blocks: vec![TestBlock::new(Header::new_from_number(10), vec![])],
			proof: CompactProof { encoded_nodes: vec![] },
			scheduling_proof: scheduling_proof.clone(),
		};
		assert!(v2_single.as_v0().is_some());

		// V2 with multiple blocks cannot be converted to V0
		let v2_multi = ParachainBlockData::<TestBlock>::V2 {
			blocks: vec![
				TestBlock::new(Header::new_from_number(10), vec![]),
				TestBlock::new(Header::new_from_number(11), vec![]),
			],
			proof: CompactProof { encoded_nodes: vec![] },
			scheduling_proof,
		};
		assert!(v2_multi.as_v0().is_none());
	}
}
