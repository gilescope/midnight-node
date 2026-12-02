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

//! Testing utilities.

use crate::{
	codec::{Codec, Decode, DecodeWithMemTracking, Encode, EncodeLike, MaxEncodedLen},
	generic::{self, LazyBlock, UncheckedExtrinsic},
	scale_info::TypeInfo,
	traits::{self, BlakeTwo256, Dispatchable, LazyExtrinsic, Lookup, OpaqueKeys, StaticLookup},
	DispatchResultWithInfo, KeyTypeId, OpaqueExtrinsic,
};
use serde::{de::Error as DeError, Deserialize, Deserializer, Serialize};
use sp_core::crypto::{key_types, ByteArray, CryptoType, Dummy};
pub use sp_core::{sr25519, H256};
use std::{cell::RefCell, fmt::Debug};

/// A dummy type which can be used instead of regular cryptographic primitives.
///
/// 1. Wraps a `u64` `AccountId` and is able to `IdentifyAccount`.
/// 2. Can be converted to any `Public` key.
/// 3. Implements `RuntimeAppPublic` so it can be used instead of regular application-specific
///    crypto.
#[derive(
	Default,
	PartialEq,
	Eq,
	Clone,
	Encode,
	Decode,
	DecodeWithMemTracking,
	Debug,
	Hash,
	Serialize,
	Deserialize,
	PartialOrd,
	Ord,
	MaxEncodedLen,
	TypeInfo,
)]
pub struct UintAuthorityId(pub u64);

impl core::fmt::Display for UintAuthorityId {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 

}
}

impl From<u64> for UintAuthorityId {
	fn from(id: u64) -> Self { unreachable!() 

}
}

impl From<UintAuthorityId> for u64 {
	fn from(id: UintAuthorityId) -> u64 { unreachable!() 

}
}

impl UintAuthorityId {
	/// Convert this authority ID into a public key.
	pub fn to_public_key<T: ByteArray>(&self) -> T { unreachable!() 



}

	/// Set the list of keys returned by the runtime call for all keys of that type.
	pub fn set_all_keys<T: Into<UintAuthorityId>>(keys: impl IntoIterator<Item = T>) { unreachable!() 

}
}

impl CryptoType for UintAuthorityId {
	type Pair = Dummy;
}

impl AsRef<[u8]> for UintAuthorityId {
	fn as_ref(&self) -> &[u8] { unreachable!() 








}
}

thread_local! {
	/// A list of all UintAuthorityId keys returned to the runtime.
	static ALL_KEYS: RefCell<Vec<UintAuthorityId>> = RefCell::new(vec![]);
}

impl sp_application_crypto::RuntimeAppPublic for UintAuthorityId {
	const ID: KeyTypeId = key_types::DUMMY;

	type Signature = TestSignature;
	type ProofOfPossession = TestSignature;

	fn all() -> Vec<Self> { unreachable!() 

}

	fn generate_pair(_: Option<Vec<u8>>) -> Self { unreachable!() 


}

	fn sign<M: AsRef<[u8]>>(&self, msg: &M) -> Option<Self::Signature> { unreachable!() 

}

	fn verify<M: AsRef<[u8]>>(&self, msg: &M, signature: &Self::Signature) -> bool { unreachable!() 

}

	fn generate_proof_of_possession(&mut self, owner: &[u8]) -> Option<Self::Signature> { unreachable!() 

}

	fn verify_proof_of_possession(&self, owner: &[u8], pop: &Self::Signature) -> bool { unreachable!() 

}

	fn to_raw_vec(&self) -> Vec<u8> { unreachable!() 

}
}

impl OpaqueKeys for UintAuthorityId {
	type KeyTypeIdProviders = ();

	fn key_ids() -> &'static [KeyTypeId] { unreachable!() 

}

	fn get_raw(&self, _: KeyTypeId) -> &[u8] { unreachable!() 

}

	fn get<T: Decode>(&self, _: KeyTypeId) -> Option<T> { unreachable!() 

}

	fn ownership_proof_is_valid(&self, _: &[u8], _: &[u8]) -> bool { unreachable!() 

}
}

impl traits::IdentifyAccount for UintAuthorityId {
	type AccountId = u64;

	fn into_account(self) -> Self::AccountId { unreachable!() 

}
}

impl StaticLookup for UintAuthorityId {
	type Source = Self;
	type Target = u64;

	fn lookup(s: Self::Source) -> Result<Self::Target, traits::LookupError> { unreachable!() 

}

	fn unlookup(t: Self::Target) -> Self::Source { unreachable!() 

}
}

impl Lookup for UintAuthorityId {
	type Source = Self;
	type Target = u64;

	fn lookup(&self, s: Self::Source) -> Result<Self::Target, traits::LookupError> { unreachable!() 

}
}

impl traits::Verify for UintAuthorityId {
	type Signer = Self;

	fn verify<L: traits::Lazy<[u8]>>(
		&self,
		_msg: L,
		signer: &<Self::Signer as traits::IdentifyAccount>::AccountId,
	) -> bool { unreachable!() 

}
}

/// A dummy signature type, to match `UintAuthorityId`.
#[derive(
	Eq,
	PartialEq,
	Clone,
	Debug,
	Hash,
	Serialize,
	Deserialize,
	Encode,
	Decode,
	DecodeWithMemTracking,
	TypeInfo,
)]
pub struct TestSignature(pub u64, pub Vec<u8>);

impl traits::Verify for TestSignature {
	type Signer = UintAuthorityId;

	fn verify<L: traits::Lazy<[u8]>>(&self, mut msg: L, signer: &u64) -> bool { unreachable!() 

}
}

/// Digest item
pub type DigestItem = generic::DigestItem;

/// Header Digest
pub type Digest = generic::Digest;

/// Block Header
pub type Header = generic::Header<u64, BlakeTwo256>;

impl Header {
	/// A new header with the given number and default hash for all other fields.
	pub fn new_from_number(number: <Self as traits::Header>::Number) -> Self { unreachable!() 







}
}

/// Testing block
#[derive(
	PartialEq, Eq, Clone, Serialize, Debug, Encode, Decode, DecodeWithMemTracking, TypeInfo,
)]
pub struct Block<Xt> {
	/// Block header
	pub header: Header,
	/// List of extrinsics
	pub extrinsics: Vec<Xt>,
}

impl<Xt> traits::HeaderProvider for Block<Xt> {
	type HeaderT = Header;
}

impl<Xt: Into<OpaqueExtrinsic>> From<Block<Xt>> for LazyBlock<Header, Xt> {
	fn from(block: Block<Xt>) -> Self { unreachable!() 

}
}

impl<Xt> EncodeLike<LazyBlock<Header, Xt>> for Block<Xt>
where
	Block<Xt>: Encode,
	LazyBlock<Header, Xt>: Encode,
{
}

impl<Xt> EncodeLike<Block<Xt>> for LazyBlock<Header, Xt>
where
	Block<Xt>: Encode,
	LazyBlock<Header, Xt>: Encode,
{
}

impl<
		Xt: 'static
			+ Codec
			+ DecodeWithMemTracking
			+ Sized
			+ Send
			+ Sync
			+ Serialize
			+ Clone
			+ Eq
			+ Debug
			+ traits::ExtrinsicLike
			+ Into<OpaqueExtrinsic>
			+ LazyExtrinsic,
	> traits::Block for Block<Xt>
{
	type Extrinsic = Xt;
	type Header = Header;
	type Hash = <Header as traits::Header>::Hash;
	type LazyBlock = LazyBlock<Header, Xt>;

	fn header(&self) -> &Self::Header { unreachable!() 

}
	fn extrinsics(&self) -> &[Self::Extrinsic] { unreachable!() 

}
	fn deconstruct(self) -> (Self::Header, Vec<Self::Extrinsic>) { unreachable!() 

}
	fn new(header: Self::Header, extrinsics: Vec<Self::Extrinsic>) -> Self { unreachable!() 

}
}

impl<'a, Xt> Deserialize<'a> for Block<Xt>
where
	Block<Xt>: Decode,
{
	fn deserialize<D: Deserializer<'a>>(de: D) -> Result<Self, D::Error> { unreachable!() 



}
}

/// Extrinsic type with `u64` accounts and mocked signatures, used in testing.
pub type TestXt<Call, Extra> = UncheckedExtrinsic<u64, Call, (), Extra>;

/// Wrapper over a `u64` that can be used as a `RuntimeCall`.
#[derive(PartialEq, Eq, Debug, Clone, Encode, Decode, DecodeWithMemTracking, TypeInfo)]
pub struct MockCallU64(pub u64);

impl Dispatchable for MockCallU64 {
	type RuntimeOrigin = u64;
	type Config = ();
	type Info = ();
	type PostInfo = ();
	fn dispatch(self, _origin: Self::RuntimeOrigin) -> DispatchResultWithInfo<Self::PostInfo> { unreachable!() 

}
}

impl From<u64> for MockCallU64 {
	fn from(value: u64) -> Self { unreachable!() 

}
}
