// This file is part of midnight-ledger.
// Copyright (C) Midnight Foundation
// SPDX-License-Identifier: Apache-2.0
// Licensed under the Apache License, Version 2.0 (the "License");
// You may not use this file except in compliance with the License.
// You may obtain a copy of the License at
// http://www.apache.org/licenses/LICENSE-2.0
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Provides mechanisms to fetch Midnight proof-related parameters and keys.

use futures::StreamExt;
#[cfg(feature = "cli")]
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use lazy_static::lazy_static;
use reqwest::Url;
use sha2::Digest;
use sha2::Sha256;
use std::env;
use std::fs::File;
use std::io;
use std::io::BufReader;
use std::io::Read;
use std::io::Seek;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;
use std::time::Instant;
use tracing::{info, warn};

/// Retrieves various static cryptographic artifacts from a data server.
/// This keeps a local file system cache of the parameters, prover keys, verifier keys, and IR, that
/// can also be fetched remotely.
///
/// The local cache is located at: `$MIDNIGHT_PP` / `$XDG_CACHE_HOME/midnight/zk-params` /
/// `$HOME/.cache/midnight/zk-params` in that order of fall-backs.
///
/// The provider knows which data is in scope, and the SHA-256 hashes of each of these. When
/// reading one of the values from cache, or fetching them, the SHA-256 hash is verified for
/// integrity.
///
/// The data provider can operate in an on-demand, or synchronous mode. In the former, if a datum
/// is *not* locally available, it is fetched when requested. In the latter, the datum is only
/// fetched when explicitly requested via a [`MidnightDataProvider::fetch`] call. Key material is
/// *always* synchronous.
#[derive(Clone)]
pub struct MidnightDataProvider {
    /// How to handle requests to fetch data
    pub fetch_mode: FetchMode,
    /// The base URL of the data store to use.
    ///
    /// Fetching an item with `name` will request it from `{base_url}/{name}`.
    pub base_url: Url,
    /// How to report status of fetching to the user
    pub output_mode: OutputMode,
    /// Additional (non-parameter) files allows to be fetched
    /// Triple of `file_path`, SHA-256 `hash`, and `description`
    pub expected_data: Vec<(&'static str, [u8; 32], &'static str)>,
    /// The path to the directory where Midnight key material is stored
    pub dir: PathBuf,
}

lazy_static! {
    /// The default base URL to use for the Midnight data provider.
    pub static ref BASE_URL: Url = Url::parse(&std::env::var("MIDNIGHT_PARAM_SOURCE").unwrap_or("https://srs.midnight.network/".to_owned())).expect("$MIDNIGHT_PARAM_SOURCE should be a valid URL");
}

/// Parse a 256-bit hex hash at const time.
pub const fn hexhash(hex: &[u8]) -> [u8; 32] {
    match const_hex::const_decode_to_array(hex) {
        Ok(hash) => hash,
        Err(_) => panic!("hash should be correct format"),
    }
}






































































































































impl MidnightDataProvider {
    /// Creates a new data provider with the default base URL.
    pub fn new(
        fetch_mode: FetchMode,
        output_mode: OutputMode,
        expected_data: Vec<(&'static str, [u8; 32], &'static str)>,
    ) -> io::Result<Self> { unreachable!() 


























}

    















    fn description(&self, name: &str) -> io::Result<&'static str> { unreachable!() 













}

    































    






















    /// Fetches a given item.
    pub async fn fetch(&self, name: &str) -> io::Result<()> { unreachable!() 


}

    /// The name of the public parameters for the given `k` value.
    pub fn name_k(k: u8) -> String { unreachable!() 

}

    /// Fetches the public parameters for a give `k`.
    pub async fn fetch_k(&self, k: u8) -> io::Result<()> { unreachable!() 

}

    // Only arise due to feature gates.
    





































































































































    /// Retrieves a file from the data provider according to the fetch mode, giving a specific
    /// error message on failure.
    pub async fn get_file(&self, name: &str, desc: &str) -> io::Result<BufReader<File>> { unreachable!() 






}
}

/// How to behave when fetching data
#[derive(Debug, Copy, Clone)]
pub enum FetchMode {
    /// Fetch on demand, whenever it gets accessed
    OnDemand,
    /// Fetch data only when explicitly requested
    Synchronous,
}

#[derive(Debug, Clone)]
/// How to output updates to the user
pub enum OutputMode {
    #[cfg(feature = "cli")]
    /// Assume an interactive CLI
    Cli(MultiProgress),
    /// Assume logging output only
    Log,
}
