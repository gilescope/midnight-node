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

/// Serializes a type as its `Display` string and deserializes it through `FromStr`, as
/// `serde_with`'s `SerializeDisplay` and `DeserializeFromStr` derives did.
macro_rules! serde_via_str {
	($ty:ty, $expecting:literal) => {
		impl serde::Serialize for $ty {
			fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
				s.collect_str(self)
			}
		}

		impl<'de> serde::Deserialize<'de> for $ty {
			fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
				struct Visitor;
				impl<'de> serde::de::Visitor<'de> for Visitor {
					type Value = $ty;
					fn expecting(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
						f.write_str($expecting)
					}
					fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<$ty, E> {
						v.parse().map_err(E::custom)
					}
					fn visit_bytes<E: serde::de::Error>(self, v: &[u8]) -> Result<$ty, E> {
						let v = core::str::from_utf8(v).map_err(E::custom)?;
						self.visit_str(v)
					}
				}
				d.deserialize_str(Visitor)
			}
		}
	};
}

pub mod ed25519;
pub mod kad;
pub mod multiaddr;
pub mod multihash;
mod peer_id;
pub use peer_id::PeerId;
