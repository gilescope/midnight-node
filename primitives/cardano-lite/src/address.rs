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

//! Shelley addresses, as far as the node reads them.
//!
//! Three fixed-length kinds are understood: base (payment and stake credential), enterprise
//! (payment only) and reward (stake only). Anything else that the replaced library could parse
//! (pointer and Byron addresses) is kept only as "some other address": every caller either
//! skips those or rejects them, exactly as it did when they parsed.

use crate::JsError;
use bech32::FromBase32;

const HASH_LEN: usize = 28;

macro_rules! hash28 {
	($(#[$doc:meta])* $name:ident) => {
		$(#[$doc])*
		#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
		pub struct $name([u8; HASH_LEN]);

		impl $name {
			/// From exactly 28 bytes; any other length is an error.
			pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, JsError> {
				<[u8; HASH_LEN]>::try_from(bytes.as_slice()).map(Self).map_err(|_| {
					JsError::from_str(&format!(
						"{}: expected {HASH_LEN} bytes, found {}",
						stringify!($name),
						bytes.len(),
					))
				})
			}

			/// The 28 bytes.
			pub fn to_bytes(&self) -> Vec<u8> {
				self.0.to_vec()
			}
		}
	};
}
hash28!(
	/// Blake2b-224 hash of an Ed25519 verification key.
	Ed25519KeyHash
);
hash28!(
	/// Blake2b-224 hash of a script.
	ScriptHash
);

/// Who may spend or delegate: the holder of a key, or a script.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Credential(Cred);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Cred {
	Key(Ed25519KeyHash),
	Script(ScriptHash),
}

impl Credential {
	/// A key credential.
	pub fn from_keyhash(hash: &Ed25519KeyHash) -> Self {
		Self(Cred::Key(hash.clone()))
	}

	/// A script credential.
	pub fn from_scripthash(hash: &ScriptHash) -> Self {
		Self(Cred::Script(hash.clone()))
	}

	/// The key hash, if this is a key credential.
	pub fn to_keyhash(&self) -> Option<Ed25519KeyHash> {
		match &self.0 {
			Cred::Key(hash) => Some(hash.clone()),
			Cred::Script(_) => None,
		}
	}

	/// The script hash, if this is a script credential.
	pub fn to_scripthash(&self) -> Option<ScriptHash> {
		match &self.0 {
			Cred::Key(_) => None,
			Cred::Script(hash) => Some(hash.clone()),
		}
	}

	/// The address header bit for this credential: 0 for a key, 1 for a script.
	fn kind_bit(&self) -> u8 {
		match &self.0 {
			Cred::Key(_) => 0,
			Cred::Script(_) => 1,
		}
	}

	fn hash(&self) -> &[u8; HASH_LEN] {
		match &self.0 {
			Cred::Key(hash) => &hash.0,
			Cred::Script(hash) => &hash.0,
		}
	}

	/// Reads the credential at `data[pos..pos + 28]`; `header` bit `bit` says key or script.
	fn read(header: u8, bit: u8, data: &[u8], pos: usize) -> Self {
		let hash: [u8; HASH_LEN] =
			data[pos..pos + HASH_LEN].try_into().expect("slice is 28 bytes long; qed");
		if header & (1 << bit) == 0 {
			Self(Cred::Key(Ed25519KeyHash(hash)))
		} else {
			Self(Cred::Script(ScriptHash(hash)))
		}
	}
}

/// An address with a payment and a stake credential.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BaseAddress {
	network: u8,
	payment: Credential,
	stake: Credential,
}

impl BaseAddress {
	/// The base address inside `addr`, if it is one.
	pub fn from_address(addr: &Address) -> Option<Self> {
		match &addr.0 {
			Addr::Base(base) => Some(base.clone()),
			_ => None,
		}
	}

	/// The payment credential.
	pub fn payment_cred(&self) -> Credential {
		self.payment.clone()
	}

	/// The stake credential.
	pub fn stake_cred(&self) -> Credential {
		self.stake.clone()
	}
}

/// An address with a payment credential only.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnterpriseAddress {
	network: u8,
	payment: Credential,
}

impl EnterpriseAddress {
	/// The enterprise address inside `addr`, if it is one.
	pub fn from_address(addr: &Address) -> Option<Self> {
		match &addr.0 {
			Addr::Enterprise(enterprise) => Some(enterprise.clone()),
			_ => None,
		}
	}

	/// The payment credential.
	pub fn payment_cred(&self) -> Credential {
		self.payment.clone()
	}
}

/// A stake (reward account) address.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RewardAddress {
	network: u8,
	payment: Credential,
}

impl RewardAddress {
	/// The reward address of `payment` on `network`.
	pub fn new(network: u8, payment: &Credential) -> Self {
		Self { network, payment: payment.clone() }
	}

	/// As a general address.
	pub fn to_address(&self) -> Address {
		Address(Addr::Reward(self.clone()))
	}
}

/// A Cardano address.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Address(Addr);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Addr {
	Base(BaseAddress),
	Enterprise(EnterpriseAddress),
	Reward(RewardAddress),
	/// A pointer or Byron address: recognised by its header, contents not read.
	Other,
}

impl Address {
	/// Decodes a bech32 address.
	///
	/// The human-readable prefix is not checked: `addr1…`, `addr_test1…` and any other prefix
	/// over the same bytes give the same address. That is how these strings have always been
	/// read here; callers that care about the prefix check it themselves.
	///
	/// ```
	/// use cardano_lite::{Address, BaseAddress};
	/// let addr = Address::from_bech32(
	///     "addr_test1qz2fxv2umyhttkxyxp8x0dlpdt3k6cwng5pxj3jhsydzer3jcu5d8ps7zex2k2xt3uqxgjqnnj83ws8lhrn648jjxtwq2ytjqp",
	/// )
	/// .unwrap();
	/// assert_eq!(addr.network_id(), Ok(0));
	/// assert!(BaseAddress::from_address(&addr).is_some());
	/// ```
	pub fn from_bech32(bech_str: &str) -> Result<Self, JsError> {
		let (_hrp, u5data) =
			bech32::decode(bech_str).map_err(|e| JsError::from_str(&e.to_string()))?;
		let data = Vec::<u8>::from_base32(&u5data)
			.map_err(|_| JsError::from_str("Can't decode data from base32"))?;
		Self::from_bytes(&data)
	}

	fn from_bytes(data: &[u8]) -> Result<Self, JsError> {
		let Some(&header) = data.first() else {
			return Err(JsError::from_str("Address: no bytes"));
		};
		let network = header & 0x0F;
		// A fixed-length kind: `len` bytes exactly, no more and no fewer.
		let exactly = |len: usize| match data.len().cmp(&len) {
			core::cmp::Ordering::Less => Err(JsError::from_str(&format!(
				"Address: not enough bytes, expected {len}, found {}",
				data.len(),
			))),
			core::cmp::Ordering::Greater => Err(JsError::from_str("Address: trailing data")),
			core::cmp::Ordering::Equal => Ok(()),
		};
		Ok(Self(match header >> 4 {
			0b0000..=0b0011 => {
				exactly(1 + 2 * HASH_LEN)?;
				Addr::Base(BaseAddress {
					network,
					payment: Credential::read(header, 4, data, 1),
					stake: Credential::read(header, 5, data, 1 + HASH_LEN),
				})
			},
			0b0110 | 0b0111 => {
				exactly(1 + HASH_LEN)?;
				Addr::Enterprise(EnterpriseAddress {
					network,
					payment: Credential::read(header, 4, data, 1),
				})
			},
			0b1110 | 0b1111 => {
				exactly(1 + HASH_LEN)?;
				Addr::Reward(RewardAddress {
					network,
					payment: Credential::read(header, 4, data, 1),
				})
			},
			0b0100 | 0b0101 | 0b1000 => Addr::Other,
			_ => {
				return Err(JsError::from_str(&format!("Address: bad address type {header:#04x}")));
			},
		}))
	}

	/// The network nibble of the header.
	pub fn network_id(&self) -> Result<u8, JsError> {
		match &self.0 {
			Addr::Base(a) => Ok(a.network),
			Addr::Enterprise(a) => Ok(a.network),
			Addr::Reward(a) => Ok(a.network),
			Addr::Other => {
				Err(JsError::from_str("network of a pointer or Byron address is not read"))
			},
		}
	}

	/// The address as bytes: a header, then the credential hashes.
	///
	/// # Panics
	/// For a pointer or Byron address, whose contents were never read. No caller encodes an
	/// address it did not build itself.
	pub fn to_bytes(&self) -> Vec<u8> {
		let (kind, network, creds): (u8, u8, Vec<&Credential>) = match &self.0 {
			Addr::Base(a) => (
				a.payment.kind_bit() << 4 | a.stake.kind_bit() << 5,
				a.network,
				vec![&a.payment, &a.stake],
			),
			Addr::Enterprise(a) => {
				(0b0110_0000 | a.payment.kind_bit() << 4, a.network, vec![&a.payment])
			},
			Addr::Reward(a) => {
				(0b1110_0000 | a.payment.kind_bit() << 4, a.network, vec![&a.payment])
			},
			Addr::Other => {
				panic!("a pointer or Byron address cannot be re-encoded: its bytes were not kept")
			},
		};
		let mut bytes = vec![kind | (network & 0x0F)];
		for cred in creds {
			bytes.extend_from_slice(cred.hash());
		}
		bytes
	}
}
