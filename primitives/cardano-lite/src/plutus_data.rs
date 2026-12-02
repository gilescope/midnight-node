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

//! Plutus data as a tree, read from and written to db-sync's detailed-schema JSON.
//!
//! The reader follows `cardano-serialization-lib` 15.0.3 (MIT) branch for branch: which JSON is
//! accepted, and what it becomes, must not differ from it.

use crate::JsError;
use serde_json::Value;
use std::str::FromStr;

/// An unsigned 64-bit number: a constructor index, or an integer known to fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BigNum(u64);

impl BigNum {
	/// Zero.
	pub fn zero() -> Self {
		Self(0)
	}

	/// Whether this is zero.
	pub fn is_zero(&self) -> bool {
		self.0 == 0
	}
}

macro_rules! bignum_from {
	($($t:ty),*) => {$(
		impl From<$t> for BigNum {
			fn from(x: $t) -> Self {
				Self(x.into())
			}
		}
	)*};
}
bignum_from!(u8, u16, u32, u64);

impl From<BigNum> for u64 {
	fn from(x: BigNum) -> Self {
		x.0
	}
}

impl TryFrom<BigNum> for u32 {
	type Error = JsError;
	fn try_from(x: BigNum) -> Result<Self, Self::Error> {
		u32::try_from(x.0).map_err(|e| JsError::from_str(&e.to_string()))
	}
}

/// An integer of any size, as Plutus data holds them.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BigInt(num_bigint::BigInt);

impl BigInt {
	/// The value, if it is non-negative and fits in 64 bits.
	pub fn as_u64(&self) -> Option<BigNum> {
		u64::try_from(&self.0).ok().map(BigNum)
	}

	/// Parses decimal digits with an optional sign, as `num_bigint` does.
	#[allow(clippy::should_implement_trait)]
	pub fn from_str(text: &str) -> Result<Self, JsError> {
		num_bigint::BigInt::from_str(text)
			.map_err(|e| JsError::from_str(&format!("{e:?}")))
			.map(Self)
	}

	/// Parses digits in the given radix.
	pub fn from_str_radix(text: &str, radix: u32) -> Result<Self, JsError> {
		num_bigint::BigInt::parse_bytes(text.as_bytes(), radix)
			.ok_or_else(|| JsError::from_str(&format!("not an integer in base {radix}: {text}")))
			.map(Self)
	}

	/// Decimal digits, with a leading `-` when negative.
	pub fn to_str(&self) -> String {
		self.0.to_string()
	}
}

impl<T: Into<num_bigint::BigInt>> From<T> for BigInt {
	fn from(x: T) -> Self {
		Self(x.into())
	}
}

/// A list of Plutus data.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlutusList(Vec<PlutusData>);

impl PlutusList {
	/// An empty list.
	pub fn new() -> Self {
		Self::default()
	}

	/// Number of elements.
	pub fn len(&self) -> usize {
		self.0.len()
	}

	/// Whether the list has no elements.
	pub fn is_empty(&self) -> bool {
		self.0.is_empty()
	}

	/// The element at `index`.
	///
	/// # Panics
	/// If `index` is out of range. Callers check [`Self::len`] first.
	pub fn get(&self, index: usize) -> PlutusData {
		self.0[index].clone()
	}

	/// Appends a copy of `elem`.
	pub fn add(&mut self, elem: &PlutusData) {
		self.0.push(elem.clone());
	}
}

impl<'a> IntoIterator for &'a PlutusList {
	type Item = &'a PlutusData;
	type IntoIter = core::slice::Iter<'a, PlutusData>;
	fn into_iter(self) -> Self::IntoIter {
		self.0.iter()
	}
}

impl From<Vec<PlutusData>> for PlutusList {
	fn from(elems: Vec<PlutusData>) -> Self {
		Self(elems)
	}
}

/// A constructor application: which alternative, and its fields.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConstrPlutusData {
	alternative: BigNum,
	data: PlutusList,
}

impl ConstrPlutusData {
	/// Alternative `alternative` applied to `data`.
	pub fn new(alternative: &BigNum, data: &PlutusList) -> Self {
		Self { alternative: *alternative, data: data.clone() }
	}

	/// Index of the alternative.
	pub fn alternative(&self) -> BigNum {
		self.alternative
	}

	/// The fields.
	pub fn data(&self) -> PlutusList {
		self.data.clone()
	}
}

/// The values stored under one map key. Plutus maps may repeat a key; the values stay in the
/// order they were read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlutusMapValues(Vec<PlutusData>);

impl PlutusMapValues {
	/// Number of values under the key.
	pub fn len(&self) -> usize {
		self.0.len()
	}

	/// Whether there are no values.
	pub fn is_empty(&self) -> bool {
		self.0.is_empty()
	}

	/// The value at `index`, if any.
	pub fn get(&self, index: usize) -> Option<PlutusData> {
		self.0.get(index).cloned()
	}
}

/// A Plutus map: keys in order of their last occurrence, each with every value read for it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlutusMap(Vec<(PlutusData, PlutusMapValues)>);

impl PlutusMap {
	/// An empty map.
	pub fn new() -> Self {
		Self::default()
	}

	/// Number of distinct keys.
	pub fn len(&self) -> usize {
		self.0.len()
	}

	/// Whether the map has no keys.
	pub fn is_empty(&self) -> bool {
		self.0.is_empty()
	}

	/// The values under `key`, if it is present.
	pub fn get(&self, key: &PlutusData) -> Option<PlutusMapValues> {
		self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
	}

	/// The distinct keys, each placed by its last occurrence.
	pub fn keys(&self) -> PlutusList {
		PlutusList(self.0.iter().map(|(k, _)| k.clone()).collect())
	}

	/// Appends `value` under `key`. A key already present moves to the back, as `hashlink`'s
	/// `entry().or_insert_with()` moved it in the replaced library: key order is observable.
	fn add_value(&mut self, key: &PlutusData, value: &PlutusData) {
		let mut values = match self.0.iter().position(|(k, _)| k == key) {
			Some(i) => self.0.remove(i).1,
			None => PlutusMapValues::default(),
		};
		values.0.push(value.clone());
		self.0.push((key.clone(), values));
	}
}

/// A piece of Plutus data.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlutusData(Kind);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Kind {
	Constr(ConstrPlutusData),
	Map(PlutusMap),
	List(PlutusList),
	Integer(BigInt),
	Bytes(Vec<u8>),
}

impl PlutusData {
	/// A constructor application.
	pub fn new_constr_plutus_data(constr: &ConstrPlutusData) -> Self {
		Self(Kind::Constr(constr.clone()))
	}

	/// A constructor with no fields.
	pub fn new_empty_constr_plutus_data(alternative: &BigNum) -> Self {
		Self(Kind::Constr(ConstrPlutusData::new(alternative, &PlutusList::new())))
	}

	/// A map.
	pub fn new_map(map: &PlutusMap) -> Self {
		Self(Kind::Map(map.clone()))
	}

	/// A list.
	pub fn new_list(list: &PlutusList) -> Self {
		Self(Kind::List(list.clone()))
	}

	/// An integer.
	pub fn new_integer(integer: &BigInt) -> Self {
		Self(Kind::Integer(integer.clone()))
	}

	/// A byte string.
	pub fn new_bytes(bytes: Vec<u8>) -> Self {
		Self(Kind::Bytes(bytes))
	}

	/// The constructor application, if this is one.
	pub fn as_constr_plutus_data(&self) -> Option<ConstrPlutusData> {
		match &self.0 {
			Kind::Constr(x) => Some(x.clone()),
			_ => None,
		}
	}

	/// The map, if this is one.
	pub fn as_map(&self) -> Option<PlutusMap> {
		match &self.0 {
			Kind::Map(x) => Some(x.clone()),
			_ => None,
		}
	}

	/// The list, if this is one.
	pub fn as_list(&self) -> Option<PlutusList> {
		match &self.0 {
			Kind::List(x) => Some(x.clone()),
			_ => None,
		}
	}

	/// The integer, if this is one.
	pub fn as_integer(&self) -> Option<BigInt> {
		match &self.0 {
			Kind::Integer(x) => Some(x.clone()),
			_ => None,
		}
	}

	/// The bytes, if this is a byte string.
	pub fn as_bytes(&self) -> Option<Vec<u8>> {
		match &self.0 {
			Kind::Bytes(x) => Some(x.clone()),
			_ => None,
		}
	}
}

/// How Plutus data is laid out as JSON. db-sync writes the detailed schema, where every value
/// is an object naming its own type; no other schema is read here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlutusDatumSchema {
	/// `{"int": 1}`, `{"bytes": "00ff"}`, `{"list": [..]}`, `{"map": [{"k": .., "v": ..}]}`,
	/// `{"constructor": 0, "fields": [..]}`.
	DetailedSchema,
}

/// Reads detailed-schema JSON into Plutus data.
///
/// ```
/// use cardano_lite::{PlutusDatumSchema::DetailedSchema, encode_json_value_to_plutus_datum};
/// let json = serde_json::json!({"constructor": 1, "fields": [{"int": 7}, {"bytes": "00ff"}]});
/// let constr = encode_json_value_to_plutus_datum(json, DetailedSchema)
///     .unwrap()
///     .as_constr_plutus_data()
///     .unwrap();
/// assert_eq!(u64::from(constr.alternative()), 1);
/// assert_eq!(constr.data().get(1).as_bytes(), Some(vec![0x00, 0xff]));
/// ```
pub fn encode_json_value_to_plutus_datum(
	value: Value,
	schema: PlutusDatumSchema,
) -> Result<PlutusData, JsError> {
	fn tag_mismatch() -> JsError {
		JsError::from_str("key does not match type")
	}
	fn list(items: &[Value], schema: PlutusDatumSchema) -> Result<PlutusList, JsError> {
		let mut list = PlutusList::new();
		for item in items {
			list.add(&encode_json_value_to_plutus_datum(item.clone(), schema)?);
		}
		Ok(list)
	}
	let Value::Object(obj) = value else {
		return Err(JsError::from_str(&format!(
			"DetailedSchema requires ALL JSON to be tagged objects, found: {value}"
		)));
	};
	if obj.len() == 1 {
		let (k, v) = obj.into_iter().next().expect("length is 1; qed");
		return match k.as_str() {
			"int" => match v {
				// The digits exactly as written: a fraction or an exponent is not an integer.
				Value::Number(x) => BigInt::from_str(x.as_str())
					.map(|x| PlutusData::new_integer(&x))
					.map_err(|_| {
						JsError::from_str(&format!("Expected an integer value but got \"{x}\""))
					}),
				_ => Err(tag_mismatch()),
			},
			"bytes" => {
				let s = v.as_str().ok_or_else(tag_mismatch)?;
				if s.starts_with("0x") {
					return Err(JsError::from_str(
						"Hex byte strings in detailed schema should NOT start with 0x and \
						 should just contain the hex characters",
					));
				}
				// Either case of hex digit is accepted, as it always has been.
				hex::decode(s)
					.map(PlutusData::new_bytes)
					.map_err(|e| JsError::from_str(&e.to_string()))
			},
			"list" => {
				Ok(PlutusData::new_list(&list(v.as_array().ok_or_else(tag_mismatch)?, schema)?))
			},
			"map" => {
				fn entry_err() -> JsError {
					JsError::from_str(
						"entry format in detailed schema map object not correct. Needs to be of \
						 form {\"k\": {\"key_type\": key}, \"v\": {\"value_type\", value}}",
					)
				}
				let mut map = PlutusMap::new();
				for entry in v.as_array().ok_or_else(tag_mismatch)? {
					// Members other than "k" and "v" are ignored, as they always have been.
					let entry = entry.as_object().ok_or_else(entry_err)?;
					let key = entry.get("k").ok_or_else(entry_err)?;
					let value = entry.get("v").ok_or_else(entry_err)?;
					let key = encode_json_value_to_plutus_datum(key.clone(), schema)?;
					map.add_value(&key, &encode_json_value_to_plutus_datum(value.clone(), schema)?);
				}
				Ok(PlutusData::new_map(&map))
			},
			invalid_key => {
				Err(JsError::from_str(&format!("key '{invalid_key}' in tagged object not valid")))
			},
		};
	}
	if obj.len() != 2 {
		return Err(JsError::from_str(
			"detailed schemas must either have only one of the following keys: \"int\", \
			 \"bytes\", \"list\" or \"map\", or both of these 2 keys: \"constructor\" + \"fields\"",
		));
	}
	let variant: BigNum =
		obj.get("constructor").and_then(|v| Some(v.as_u64()?.into())).ok_or_else(|| {
			JsError::from_str(
				"tagged constructors must contain an unsigned integer called \"constructor\"",
			)
		})?;
	let fields = obj.get("fields").and_then(|f| f.as_array()).ok_or_else(|| {
		JsError::from_str("tagged constructors must contian a list called \"fields\"")
	})?;
	Ok(PlutusData::new_constr_plutus_data(&ConstrPlutusData::new(&variant, &list(fields, schema)?)))
}

/// Writes Plutus data as detailed-schema JSON; the inverse of
/// [`encode_json_value_to_plutus_datum`] on everything that function produces.
pub fn decode_plutus_datum_to_json_value(
	datum: &PlutusData,
	schema: PlutusDatumSchema,
) -> Result<Value, JsError> {
	fn tagged(tag: &str, value: Value) -> Value {
		Value::Object([(tag.to_owned(), value)].into_iter().collect())
	}
	let items = |list: &PlutusList| {
		list.into_iter()
			.map(|x| decode_plutus_datum_to_json_value(x, schema))
			.collect::<Result<Vec<_>, _>>()
	};
	Ok(match &datum.0 {
		Kind::Constr(constr) => Value::Object(
			[
				("constructor".to_owned(), Value::from(u64::from(constr.alternative))),
				("fields".to_owned(), Value::from(items(&constr.data)?)),
			]
			.into_iter()
			.collect(),
		),
		Kind::Map(map) => {
			let mut entries = Vec::new();
			for (key, values) in &map.0 {
				for value in &values.0 {
					let k = decode_plutus_datum_to_json_value(key, schema)?;
					let v = decode_plutus_datum_to_json_value(value, schema)?;
					entries.push(Value::Object(
						[("k".to_owned(), k), ("v".to_owned(), v)].into_iter().collect(),
					));
				}
			}
			tagged("map", Value::from(entries))
		},
		Kind::List(list) => tagged("list", Value::from(items(list)?)),
		Kind::Integer(int) => {
			let number = serde_json::Number::from_str(&int.to_str())
				.map_err(|e| JsError::from_str(&e.to_string()))?;
			tagged("int", Value::Number(number))
		},
		Kind::Bytes(bytes) => tagged("bytes", Value::from(hex::encode(bytes))),
	})
}

/// Transaction metadata: only the two shapes the bridge builds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionMetadatum(Metadatum);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Metadatum {
	Bytes(Vec<u8>),
	List(MetadataList),
}

impl TransactionMetadatum {
	/// A byte string. Cardano caps one metadata byte string at 64 bytes.
	pub fn new_bytes(bytes: Vec<u8>) -> Result<Self, JsError> {
		const MD_MAX_LEN: usize = 64;
		if bytes.len() > MD_MAX_LEN {
			return Err(JsError::from_str(&format!(
				"Max metadata bytes too long: {}, max = {MD_MAX_LEN}",
				bytes.len(),
			)));
		}
		Ok(Self(Metadatum::Bytes(bytes)))
	}

	/// A list.
	pub fn new_list(list: &MetadataList) -> Self {
		Self(Metadatum::List(list.clone()))
	}
}

/// A list of transaction metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetadataList(Vec<TransactionMetadatum>);

impl MetadataList {
	/// An empty list.
	pub fn new() -> Self {
		Self::default()
	}

	/// Appends a copy of `elem`.
	pub fn add(&mut self, elem: &TransactionMetadatum) {
		self.0.push(elem.clone());
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	fn read(v: Value) -> PlutusData {
		encode_json_value_to_plutus_datum(v, PlutusDatumSchema::DetailedSchema).unwrap()
	}

	/// A key read again moves behind every key read since its previous occurrence: the order
	/// `hashlink`'s `entry().or_insert_with()` gave the replaced library. Callers read `keys()`
	/// in this order, so it is part of what every node must agree on.
	#[test]
	fn repeated_map_key_moves_to_the_back() {
		let map = read(json!({"map": [
			{"k": {"int": 1}, "v": {"int": 10}},
			{"k": {"int": 2}, "v": {"int": 20}},
			{"k": {"int": 1}, "v": {"int": 11}},
		]}))
		.as_map()
		.unwrap();
		let keys = map.keys();
		let ints: Vec<_> = keys.into_iter().map(|k| k.as_integer().unwrap().to_str()).collect();
		assert_eq!(ints, ["2", "1"]);
		let ones = map.get(&read(json!({"int": 1}))).unwrap();
		assert_eq!(
			(ones.get(0), ones.get(1)),
			(Some(read(json!({"int": 10}))), Some(read(json!({"int": 11}))))
		);
	}
}
