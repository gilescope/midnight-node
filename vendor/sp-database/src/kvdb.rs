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

/// A wrapper around `kvdb::Database` that implements `sp_database::Database` trait
use ::kvdb::{DBTransaction, KeyValueDB};
use std::collections::HashMap;
#[cfg(debug_assertions)]
use std::collections::HashSet;

use crate::{error, Change, ColumnId, Database, Transaction};

struct DbAdapter<D: KeyValueDB + 'static>(D);

fn handle_err<T>(result: std::io::Result<T>) -> T { unreachable!() 






}

/// Read the reference counter for a key.
fn read_counter(
	db: &dyn KeyValueDB,
	col: ColumnId,
	key: &[u8],
) -> error::Result<(Vec<u8>, Option<u32>)> { unreachable!() 

















}

enum RefCountedOp {
	Store(Vec<u8>),
	Reference,
	Release,
}

/// Commit a transaction to a KeyValueDB.
///
/// Ref-counted ops on the same `(col, key)` are replayed in order against one on-disk counter
/// read, then the final counter/value state is emitted. Without this, multiple
/// `Store`/`Reference`/`Release` in one tx would each read the stale on-disk counter and write
/// back to the same counter key — the underlying batch keeps only the last `put`, collapsing N
/// ops into one.
///
/// `Set`/`Remove` are emitted in submission order; ref-counted ops are emitted afterwards.
/// Debug builds assert that raw and ref-counted ops are not mixed on the same `(col, key)`.
fn commit_impl<H: Clone + AsRef<[u8]>>(
	db: &dyn KeyValueDB,
	transaction: Transaction<H>,
) -> error::Result<()> { unreachable!() 




























































































}

/// Wrap generic kvdb-based database into a trait object that implements [`Database`].
pub fn as_database<D, H>(db: D) -> std::sync::Arc<dyn Database<H>>
where
	D: KeyValueDB + 'static,
	H: Clone + AsRef<[u8]>,
{ unreachable!() 

}

impl<D: KeyValueDB, H: Clone + AsRef<[u8]>> Database<H> for DbAdapter<D> {
	fn commit(&self, transaction: Transaction<H>) -> error::Result<()> { unreachable!() 

}

	fn get(&self, col: ColumnId, key: &[u8]) -> Option<Vec<u8>> { unreachable!() 

}

	fn contains(&self, col: ColumnId, key: &[u8]) -> bool { unreachable!() 

}
}

/// RocksDB-specific adapter that implements `optimize_db` via `force_compact`.
#[cfg(feature = "rocksdb")]
pub struct RocksDbAdapter(kvdb_rocksdb::Database);

#[cfg(feature = "rocksdb")]
impl<H: Clone + AsRef<[u8]>> Database<H> for RocksDbAdapter {
	fn commit(&self, transaction: Transaction<H>) -> error::Result<()> { unreachable!() 

}

	fn get(&self, col: ColumnId, key: &[u8]) -> Option<Vec<u8>> { unreachable!() 

}

	fn contains(&self, col: ColumnId, key: &[u8]) -> bool { unreachable!() 

}

	fn optimize_db_col(&self, col: ColumnId) -> error::Result<()> { unreachable!() 

}
}

/// Wrap RocksDB database into a trait object with `optimize_db` support.
#[cfg(feature = "rocksdb")]
pub fn as_rocksdb_database<H>(db: kvdb_rocksdb::Database) -> std::sync::Arc<dyn Database<H>>
where
	H: Clone + AsRef<[u8]>,
{ unreachable!() 

}
