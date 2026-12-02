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

//! A small thread-safe cache for the transaction-validation results.
//!
//! Bounded by entry count, least recently used evicted first. An entry also expires when it has
//! not been read or written for `time_to_idle`, and, if set, `time_to_live` after it was written.
//! Expired entries are dropped when next looked up. It only ever saves recomputing a validation,
//! so what it holds never changes a result: a miss recomputes.

use lru::LruCache;
use std::{
	hash::Hash,
	num::NonZeroUsize,
	sync::Mutex,
	time::{Duration, Instant},
};

struct Slot<V> {
	value: V,
	written: Instant,
	touched: Instant,
}

/// See the module docs.
pub struct BoundedCache<K: Hash + Eq, V> {
	map: Mutex<LruCache<K, Slot<V>>>,
	time_to_idle: Duration,
	time_to_live: Option<Duration>,
}

impl<K: Hash + Eq, V: Clone> BoundedCache<K, V> {
	/// A cache of at most `capacity` entries.
	///
	/// # Panics
	/// If `capacity` is zero.
	pub fn new(capacity: u64, time_to_idle: Duration, time_to_live: Option<Duration>) -> Self {
		let capacity = usize::try_from(capacity).ok().and_then(NonZeroUsize::new);
		let capacity = capacity.expect("cache capacity is a non-zero constant; qed");
		Self { map: Mutex::new(LruCache::new(capacity)), time_to_idle, time_to_live }
	}

	/// The value under `key`, unless absent or expired.
	pub fn get(&self, key: &K) -> Option<V> {
		self.get_at(key, Instant::now())
	}

	/// Stores `value` under `key`, evicting the least recently used entry when full.
	pub fn insert(&self, key: K, value: V) {
		self.insert_at(key, value, Instant::now())
	}

	/// Drops `key`, if present.
	pub fn invalidate(&self, key: &K) {
		self.lock().pop(key);
	}

	/// Entries held, expired ones included until they are next looked up.
	pub fn entry_count(&self) -> u64 {
		self.lock().len() as u64
	}

	fn get_at(&self, key: &K, now: Instant) -> Option<V> {
		let mut map = self.lock();
		let slot = map.get_mut(key)?;
		let idle = now.saturating_duration_since(slot.touched) > self.time_to_idle;
		let old = self
			.time_to_live
			.is_some_and(|ttl| now.saturating_duration_since(slot.written) > ttl);
		if idle || old {
			map.pop(key);
			return None;
		}
		slot.touched = now;
		Some(slot.value.clone())
	}

	fn insert_at(&self, key: K, value: V, now: Instant) {
		self.lock().put(key, Slot { value, written: now, touched: now });
	}

	fn lock(&self) -> std::sync::MutexGuard<'_, LruCache<K, Slot<V>>> {
		// A panic while holding the lock leaves the map consistent (every operation is a
		// single LruCache call), so a poisoned lock is still safe to use.
		self.map.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const MIN: Duration = Duration::from_secs(60);

	#[test]
	fn evicts_the_least_recently_used_when_full() {
		let cache = BoundedCache::new(2, MIN, None);
		let t = Instant::now();
		cache.insert_at(1, "a", t);
		cache.insert_at(2, "b", t);
		assert_eq!(cache.get_at(&1, t), Some("a")); // 1 is now the most recent
		cache.insert_at(3, "c", t);
		assert_eq!(
			(cache.get_at(&1, t), cache.get_at(&2, t), cache.get_at(&3, t)),
			(Some("a"), None, Some("c"))
		);
		assert_eq!(cache.entry_count(), 2);
	}

	#[test]
	fn expires_after_idle_time_but_reads_keep_it_alive() {
		let cache = BoundedCache::new(8, MIN, None);
		let t = Instant::now();
		cache.insert_at(1, 'x', t);
		assert_eq!(cache.get_at(&1, t + MIN / 2), Some('x'));
		assert_eq!(cache.get_at(&1, t + MIN), Some('x')); // idle for MIN / 2 only
		assert_eq!(cache.get_at(&1, t + MIN * 3), None);
		assert_eq!(cache.entry_count(), 0);
	}

	#[test]
	fn expires_after_time_to_live_even_when_read() {
		let cache = BoundedCache::new(8, MIN * 5, Some(MIN));
		let t = Instant::now();
		cache.insert_at(1, 'x', t);
		assert_eq!(cache.get_at(&1, t + MIN / 2), Some('x'));
		assert_eq!(cache.get_at(&1, t + MIN * 2), None);
	}

	#[test]
	fn rewriting_restarts_the_clocks_and_invalidate_drops() {
		let cache = BoundedCache::new(8, MIN * 5, Some(MIN));
		let t = Instant::now();
		cache.insert_at(1, 'x', t);
		cache.insert_at(1, 'y', t + MIN);
		assert_eq!(cache.get_at(&1, t + MIN + MIN / 2), Some('y'));
		cache.invalidate(&1);
		assert_eq!(cache.get_at(&1, t + MIN + MIN / 2), None);
	}
}
