// This file is part of midnight-node.
// Copyright (C) Midnight Foundation
// SPDX-License-Identifier: Apache-2.0
// Licensed under the Apache License, Version 2.0 (the "License");
// You may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! The Cardano data this node reads, and nothing else.
//!
//! Datums reach the node as db-sync's detailed-schema JSON, never as CBOR, and addresses as
//! bech32 text. This crate holds the tree those decode into and the two decoders. It replaces
//! `cardano-serialization-lib` for that purpose and keeps the names its callers use.
//!
//! **The decoders must accept exactly what the library accepted and produce the same value.**
//! Every node has to read the same db-sync row the same way; a stricter or looser reader on
//! one node is a consensus fault. Anything that looks lenient below is so on purpose, and is
//! held to the original by a differential test.

#![deny(missing_docs)]

mod address;
mod plutus_data;

pub use address::{
	Address, BaseAddress, Credential, Ed25519KeyHash, EnterpriseAddress, RewardAddress, ScriptHash,
};
pub use plutus_data::{
	BigInt, BigNum, ConstrPlutusData, MetadataList, PlutusData, PlutusDatumSchema, PlutusList,
	PlutusMap, PlutusMapValues, TransactionMetadatum, decode_plutus_datum_to_json_value,
	encode_json_value_to_plutus_datum,
};

/// Why a value could not be read. Carries the same wording the replaced library produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsError(String);

impl JsError {
	/// An error with the given message.
	pub fn from_str(msg: &str) -> Self {
		Self(msg.to_owned())
	}
}

impl core::fmt::Display for JsError {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for JsError {}
