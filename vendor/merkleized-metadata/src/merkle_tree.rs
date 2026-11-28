use crate::types::{Hash, Type};
use alloc::{
	collections::{BTreeMap, VecDeque},
	format,
	string::String,
	vec::Vec,
};
use array_bytes::Hexify;
use codec::{Compact, Encode};
use core::{cmp::Ordering, fmt::Debug, iter::Peekable};

/// A node of a [`MerkleTree`].
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum MerkleTreeNode {
	Node { left: Hash, right: Hash },
	Leaf { leaf_index: Compact<u32>, ty: Type },
}

impl MerkleTreeNode {
	fn hash(&self) -> Hash {
		match self {
			Self::Node { left, right } => blake3::hash(&(left, right).encode()).into(),
			Self::Leaf { ty, .. } => blake3::hash(&ty.encode()).into(),
		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeId {
	Enumeration { type_id: u32, variant: u32 },
	Other(u32),
}

impl TypeId {
	/// Returns the actual `type_id`.
	pub fn type_id(&self) -> u32 {
		match self {
			Self::Enumeration { type_id, .. } => *type_id,
			Self::Other(id) => *id,
		}
	}
}

impl PartialOrd for TypeId {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> { unreachable!() 

}
}

impl Ord for TypeId {
	fn cmp(&self, other: &Self) -> Ordering {
		match (self, other) {
			(
				Self::Enumeration { type_id, variant },
				Self::Enumeration { type_id: type_id_o, variant: variant_o },
			) =>
				if type_id == type_id_o {
					variant.cmp(variant_o)
				} else {
					type_id.cmp(type_id_o)
				},
			(s, o) => s.type_id().cmp(&o.type_id()),
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct NodeIndex(usize);

impl NodeIndex {
	/// Returns if this is the root node index.
	fn is_root(self) -> bool { unreachable!() 

}

	/// Returns the index of the parent.
	fn parent(self) -> Self { unreachable!() 





}

	/// Returns `true` if this this is a left child?
	fn is_left_child(self) -> bool { unreachable!() 

}

	/// Returns the level of this index.
	fn level(self) -> usize { unreachable!() 

}

	//// Return the index of the right child.
	fn right_child(self) -> Self { unreachable!() 

}

	//// Return the index of the left child.
	fn left_child(self) -> Self { unreachable!() 

}

	/// Returns `true` if `other` is a descendent.
	fn is_descendent(self, other: Self) -> bool { unreachable!() 
















}
}

/// A proof containing all the nodes to decode a specific extrinsic.
///
///
/// # Example:
///
/// ```ignore
///      0
///    /   \
///   1     2
///  / \   / \
/// 3   4 5   6
/// ```
///
/// Let's assume we want to have a proof for `4` and `6`:
///
/// - `leaves`: `[u32, u16]`
/// - `leaf_indices`: `[4, 6]`
/// - `nodes`: `[hashOf(3), hashOf(5)]`
#[derive(Clone, Debug, PartialEq, Eq, Encode)]
pub struct Proof {
	/// The leaves of the tree.
	///
	/// They are sorted that the left most leaves are first.
	pub leaves: Vec<Type>,
	/// The indices of the leaves in the tree, in the same order as `leaves`.
	pub leaf_indices: Vec<u32>,
	/// All the node hashes that can not be calculated out of the `leaves`.
	///
	/// These are all the nodes that are required to proof that all the `leaves` are part of the
	/// same merkle tree.
	///
	/// They are sorted from left to right, from the root to the leaf.
	pub nodes: Vec<Hash>,
}

/// Merkle tree used to calculate the root hash of the metadata.
///
/// The internal representation is a complete binary tree with all the
/// leaves being the type ids.
pub struct MerkleTree {
	root_hash: Hash,
	nodes: BTreeMap<Hash, MerkleTreeNode>,
	type_id_to_leaf_index: BTreeMap<TypeId, usize>,
	node_index_to_hash: BTreeMap<NodeIndex, Hash>,
}

impl MerkleTree {
	/// Create the merkle tree using the given `leaves`.
	///
	/// The `leaves` are inserted in order.
	pub fn new(leaves: impl IntoIterator<Item = (TypeId, Type)>) -> Self {
		let mut nodes = BTreeMap::default();

		let mut type_id_to_leaf_index = BTreeMap::<TypeId, usize>::default();

		let mut intermediate_nodes = leaves
			.into_iter()
			.enumerate()
			.map(|(leaf_index, (type_id, ty))| {
				let element = MerkleTreeNode::Leaf { ty, leaf_index: (leaf_index as u32).into() };

				let hash = element.hash();
				type_id_to_leaf_index.insert(type_id, leaf_index);

				nodes.insert(hash, element);

				hash
			})
			.collect::<VecDeque<_>>();

		let mut hashes = VecDeque::<Hash>::default();

		while intermediate_nodes.len() > 1 {
			let right = intermediate_nodes.pop_back().expect("We have more than one element; qed");
			hashes.push_front(right);
			let left = intermediate_nodes.pop_back().expect("We have more than one element; qed");
			hashes.push_front(left);

			let element = MerkleTreeNode::Node { left, right };
			let hash = element.hash();

			nodes.insert(hash, element);

			intermediate_nodes.push_front(hash);
		}

		let root_hash = intermediate_nodes.pop_back().unwrap_or_default();
		hashes.push_front(root_hash);

		Self {
			root_hash,
			nodes,
			type_id_to_leaf_index,
			node_index_to_hash: hashes
				.into_iter()
				.enumerate()
				.map(|(i, h)| (NodeIndex(i), h))
				.collect(),
		}
	}

	/// Returns the root hash.
	pub fn root(&self) -> Hash {
		self.root_hash
	}

	/// Build a proof that includes the given `type_ids`.
	pub fn build_proof(&self, type_ids: impl IntoIterator<Item = TypeId>) -> Result<Proof, String> { unreachable!() 




















































}

	/// Collect all the node hashes required to access the leaves.
	///
	/// All node hashes that can be caculated by using the leaves, are not added to the list of node
	/// hashes. The node hashes are ordered from left to right per level. The function starts at
	/// `leaf_node_index` and goes up to `stop_at_parent`. For `stop_at_parent`
	/// both childs are processed and then the function.
	fn collect_node_hashes<'a, I: Iterator<Item = &'a NodeIndex>>(
		&self,
		stop_at_parent: NodeIndex,
		leaf_node_index: NodeIndex,
		leaves: &mut Peekable<I>,
		node_hashes: &mut Vec<Hash>,
	) -> Result<(), String> { unreachable!() 

















































}
}

#[cfg(test)]
mod tests {
	use std::fs;

	use array_bytes::Dehexify;
	use codec::Decode;
	use frame_metadata::RuntimeMetadataPrefixed;

	use super::*;
	use crate::{
		extrinsic_decoder::decode_extrinsic_and_collect_type_ids,
		from_frame_metadata::FrameMetadataPrepared,
		generate_proof_for_extrinsic, generate_proof_for_extrinsic_parts,
		types::{TypeDef, TypeDefArray, TypeRef},
		SignedExtrinsicData,
	};

	#[test]
	fn merkle_tree_works() {
		for num_leaves in [5, 8, 10, 20, 23, 34, 37, 40] {
			println!("Running with {num_leaves}");

			let types = (0..num_leaves).map(|n| {
				(
					TypeId::Other(n),
					Type {
						path: Vec::new(),
						type_id: n.into(),
						type_def: TypeDef::Array(TypeDefArray { len: 1, type_param: TypeRef::U8 }),
					},
				)
			});

			let merkle_tree = MerkleTree::new(types.clone());

			let mut levels = BTreeMap::from_iter([(0, vec![merkle_tree.root_hash])]);

			fn collect_levels(
				levels: &mut BTreeMap<u32, Vec<Hash>>,
				level: u32,
				merkle_tree: &MerkleTree,
				node_hash: Hash,
			) {
				match merkle_tree.nodes.get(&node_hash).unwrap() {
					MerkleTreeNode::Leaf { .. } => {},
					MerkleTreeNode::Node { left, right } => {
						levels.entry(level).or_default().push(*left);
						levels.entry(level).or_default().push(*right);

						collect_levels(levels, level + 1, merkle_tree, *left);
						collect_levels(levels, level + 1, merkle_tree, *right);
					},
				}
			}

			collect_levels(&mut levels, 1, &merkle_tree, merkle_tree.root_hash);
			assert!(!levels.is_empty());
			// Check that the numbers of levels is correct.
			assert_eq!((merkle_tree.nodes.len() as f32).log2().ceil() as usize, levels.len());

			// Ensure it is a complete binary tree
			while let Some((level, nodes)) = levels.pop_first() {
				if levels.is_empty() {
					assert!(2u32.pow(level) >= nodes.len() as u32);
				} else {
					assert_eq!(2u32.pow(level), nodes.len() as u32);
				}
			}
		}
	}

	fn get_hash(
		leaf_indices: &mut &[u32],
		leaves: &mut &[Type],
		nodes: &mut &[Hash],
		node_index: NodeIndex,
		merkle_tree: &MerkleTree,
	) -> Hash {
		let is_descendent = if leaf_indices.is_empty() {
			false
		} else {
			let current_leaf = NodeIndex(leaf_indices[0] as usize);

			if node_index == current_leaf {
				let hash = blake3::hash(&leaves[0].encode());

				*leaves = &leaves[1..];
				*leaf_indices = &leaf_indices[1..];
				return hash.into();
			}

			node_index.is_descendent(current_leaf)
		};

		if !is_descendent {
			let res = nodes[0];
			*nodes = &nodes[1..];
			return res;
		}

		let left_child = node_index.left_child();
		let left = get_hash(leaf_indices, leaves, nodes, left_child, merkle_tree);

		assert_eq!(
			left,
			*merkle_tree.node_index_to_hash.get(&left_child).unwrap(),
			"Found wrong {left_child:?}"
		);

		let right_child = node_index.right_child();
		let right = get_hash(leaf_indices, leaves, nodes, right_child, merkle_tree);

		assert_eq!(
			right,
			*merkle_tree.node_index_to_hash.get(&right_child).unwrap(),
			"Found wrong {right_child:?}"
		);

		blake3::hash(&(left, right).encode()).into()
	}

	// `Balances::transfer_keep_alive`
	const TEST_EXT: &str = "0x2d028400d43593c715fdd31c61141abd04a99fd6822c8558854ccde39a5684e7a56da27d01bce7c8f572d39cee240e3d50958f68a5c129e0ac0d4eb9222de70abdfa8c44382a78eded433782e6b614a97d8fd609a3f20162f3f3b3c16e7e8489b2bd4fa98c070000000403008eaf04151687736326c9fea17e25fc5287613693c912909cb226aa4794f26a4828";
	const TEST_CALL: &str =
		"0x04030052bc71c1eca5353749542dfdf0af97bf764f9c2f44e860cd485f1cd86400f6490f0080c6a47e8d03";
	const TEST_ADDITIONAL_SIGNED: &str = "0x00b2590f001800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";

	#[test]
	fn generate_proof() {
		let metadata = String::from_utf8(
			fs::read(format!("{}/fixtures/rococo_metadata_v15", env!("CARGO_MANIFEST_DIR")))
				.unwrap(),
		)
		.unwrap();

		let metadata = Option::<Vec<u8>>::decode(
			&mut &Vec::<u8>::dehexify(metadata.strip_suffix("\n").unwrap()).unwrap()[..],
		)
		.unwrap()
		.unwrap();

		let metadata = RuntimeMetadataPrefixed::decode(&mut &metadata[..]).unwrap().1;

		let proof = generate_proof_for_extrinsic(
			&Vec::<u8>::dehexify(TEST_EXT).unwrap(),
			Some(&Vec::<u8>::dehexify(TEST_ADDITIONAL_SIGNED).unwrap()),
			&metadata,
		)
		.unwrap();

		let prepared = FrameMetadataPrepared::prepare(&metadata).unwrap();
		let type_information = prepared.as_type_information().unwrap();
		let ext = Vec::<u8>::dehexify(TEST_EXT).unwrap();
		let ext_ptr = &mut &ext[..];

		// Check that we have included all the required types in the proof.
		let accessed_types = decode_extrinsic_and_collect_type_ids(
			ext_ptr,
			Some(&Vec::<u8>::dehexify(TEST_ADDITIONAL_SIGNED).unwrap()),
			&type_information,
			proof.leaves.iter(),
		)
		.unwrap();
		assert!(ext_ptr.is_empty());

		let merkle_tree = MerkleTree::new(prepared.as_type_information().unwrap().types);
		let proof2 = merkle_tree.build_proof(accessed_types).unwrap();

		assert_eq!(proof, proof2);

		let root_hash = get_hash(
			&mut &proof.leaf_indices[..],
			&mut &proof.leaves[..],
			&mut &proof.nodes[..],
			NodeIndex(0),
			&merkle_tree,
		);
		assert_eq!(merkle_tree.root().hexify_prefixed(), root_hash.hexify_prefixed(),);
	}

	#[test]
	fn ensure_type_ids_included_in_proof() {
		let metadata = String::from_utf8(
			fs::read(format!("{}/fixtures/rococo_metadata_v15", env!("CARGO_MANIFEST_DIR")))
				.unwrap(),
		)
		.unwrap();

		let metadata = Option::<Vec<u8>>::decode(
			&mut &Vec::<u8>::dehexify(metadata.strip_suffix("\n").unwrap()).unwrap()[..],
		)
		.unwrap()
		.unwrap();

		let metadata = RuntimeMetadataPrefixed::decode(&mut &metadata[..]).unwrap().1;

		let proof = generate_proof_for_extrinsic(
			&Vec::<u8>::dehexify(TEST_EXT).unwrap(),
			Some(&Vec::<u8>::dehexify(TEST_ADDITIONAL_SIGNED).unwrap()),
			&metadata,
		)
		.unwrap();

		let prepared = FrameMetadataPrepared::prepare(&metadata).unwrap();

		let type_information = prepared.as_type_information().unwrap();
		let signed_extensions = &type_information.extrinsic_metadata.signed_extensions;
		for extension in signed_extensions {
			println!("SignedExtension: {}", extension.identifier);

			if let Some(id) = extension.included_in_extrinsic.id() {
				assert!(proof.leaves.iter().any(|l| l.type_id.0 == id));
			}

			if let Some(id) = extension.included_in_signed_data.id() {
				assert!(proof.leaves.iter().any(|l| l.type_id.0 == id));
			}
		}
	}

	#[test]
	fn generate_proof_for_call() {
		let metadata = String::from_utf8(
			fs::read(format!("{}/fixtures/rococo_metadata_v15", env!("CARGO_MANIFEST_DIR")))
				.unwrap(),
		)
		.unwrap();

		let metadata = Option::<Vec<u8>>::decode(
			&mut &Vec::<u8>::dehexify(metadata.strip_suffix("\n").unwrap()).unwrap()[..],
		)
		.unwrap()
		.unwrap();

		let metadata = RuntimeMetadataPrefixed::decode(&mut &metadata[..]).unwrap().1;

		let signed_ext_data = SignedExtrinsicData {
			included_in_signed_data: &Vec::<u8>::dehexify(TEST_ADDITIONAL_SIGNED).unwrap(),
			included_in_extrinsic: &Vec::<u8>::dehexify("0x07000000").unwrap(),
		};

		let proof = generate_proof_for_extrinsic_parts(
			&Vec::<u8>::dehexify(TEST_CALL).unwrap(),
			Some(signed_ext_data),
			&metadata,
		)
		.unwrap();

		let prepared = FrameMetadataPrepared::prepare(&metadata).unwrap();
		let type_information = prepared.as_type_information().unwrap();

		// Decoding the extrinsic using this proof should work.
		decode_extrinsic_and_collect_type_ids(
			&mut &Vec::<u8>::dehexify(TEST_EXT).unwrap()[..],
			Some(&Vec::<u8>::dehexify(TEST_ADDITIONAL_SIGNED).unwrap()),
			&type_information,
			proof.leaves.iter(),
		)
		.unwrap();

		let merkle_tree = MerkleTree::new(prepared.as_type_information().unwrap().types);

		let root_hash = get_hash(
			&mut &proof.leaf_indices[..],
			&mut &proof.leaves[..],
			&mut &proof.nodes[..],
			NodeIndex(0),
			&merkle_tree,
		);
		assert_eq!(merkle_tree.root().hexify_prefixed(), root_hash.hexify_prefixed());
	}
}
