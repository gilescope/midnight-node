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

use midnight_circuits::instructions::AssignmentInstructions;
use midnight_proofs::{circuit::Layouter, plonk::Error};
use midnight_zk_stdlib::ZkStdLib;

use crate::{
    ir_instructions::F,
    ir_types::{CircuitValue, IrValue},
};

/// Assigns a fixed (constant) in-circuit value from a concrete [`IrValue`].
///
/// Unlike [`assign_incircuit`](crate::ir_instructions::assign::assign_incircuit),
/// which assigns (possibly secret) witness values supplied by the prover, this
/// bakes `value` into the circuit as a constant via `assign_fixed`. The value is
/// known at keygen time and is therefore part of the circuit definition.
///
/// Supported on every value type.
pub fn assign_constant_incircuit(
    std_lib: &ZkStdLib,
    layouter: &mut impl Layouter<F>,
    value: &IrValue,
) -> Result<CircuitValue, Error> { unreachable!() 






























































}
