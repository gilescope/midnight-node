// This file is part of MIDNIGHT-ZK.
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

use std::{
    collections::BTreeMap,
    fs, io,
    io::Write,
    sync::{Arc, Mutex, OnceLock},
};

use ff::{Field, FromUniformBytes, PrimeField};
use goldenfile::Mint;
use midnight_curves::Fq;
use midnight_proofs::{
    circuit::Layouter,
    dev::cost_model::{circuit_model, CircuitModel, COST_MEASURE_END, COST_MEASURE_START},
    plonk::Circuit,
};
use serde_json::{json, Map, Value};

/// Marks the start of the cost-model measurement window inside a `synthesize`
/// function.
///
/// Place this call immediately **before** the operation whose row cost you want
/// to isolate. Pair with [`cost_measure_end`]. When both markers are
/// present, the cost-model will report `rows` as the span covered by the
/// marked section rather than the full circuit row count.
///
/// If just the beginning is set, the circuit will count from that point till
/// the end. If only the end is set, the full circuit will be counted.
///
/// ```ignore
/// fn synthesize(&self, config: ..., mut layouter: ...) {
///     let x = chip.assign(&mut layouter, ...)?;
///
///     cost_measure_start(&mut layouter);
///     let res = chip.add(&mut layouter, &x, &y)?;
///     cost_measure_end(&mut layouter);
/// }
/// ```
pub fn cost_measure_start<F: Field>(layouter: &mut impl Layouter<F>) { unreachable!() 

}

/// Marks the end of the cost-model measurement window inside a `synthesize`
/// function.
///
/// See [`cost_measure_start`].
pub fn cost_measure_end<F: Field>(layouter: &mut impl Layouter<F>) { unreachable!() 

}

/// Obtains the cost-model provided by `[ModelCircuit] of `circuit` .
/// Serializes the cost-model into a `csv`.
///
/// If the reference `csv` differs in a future benchmark, performance of the
/// module has changed. An alert is triggered by `goldenfile` which requires
/// manual inspection. If the change is approved, a new reference `goldenfile`
/// can be writen over the old one.`
///
/// Does nothing on Windows since goldenfiles do not work due to different line
/// endings.
#[cfg(not(target_os = "windows"))]
pub fn circuit_to_json<F>(chip_name: &str, op_name: &str, circuit: impl Circuit<F>)
where
    F: FromUniformBytes<64> + Ord,
{
    // Store model only when tests are run in BLS12-381 (i.e. when the
    // native scalar is BLS's scalar
    if F::MODULUS == Fq::MODULUS {
        let model = circuit_model::<F, 48, 32>(&circuit);
        update_json(chip_name, op_name, model).expect("csv generation failed");
    }
}

#[cfg(target_os = "windows")]
/// Does nothing on Windows since goldenfiles do not work due to different line
/// endings.
pub fn circuit_to_json<F>(chip_name: &str, op_name: &str, circuit: impl Circuit<F>)
where
    F: FromUniformBytes<64> + Ord,
{
}

// Use OnceLock to initialize the Arc<Mutex<()>>
static FILE_MUTEX: OnceLock<Arc<Mutex<()>>> = OnceLock::new();

fn get_file_mutex() -> &'static Arc<Mutex<()>> { unreachable!() 

}

fn update_json(chip_name: &str, op_name: &str, model: CircuitModel) -> io::Result<()> { unreachable!() 






























}

fn sort_json(value: Value) -> Value { unreachable!() 















}

fn report_model_json(model: &CircuitModel, json_value: &mut Value) -> io::Result<()> { unreachable!() 
































}
