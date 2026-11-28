// This file is part of MIDNIGHT-ZK.
// Copyright (C) 2025 Midnight Foundation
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

use midnight_proofs::{
    circuit::Layouter,
    plonk::{Error, Expression},
};

use crate::{
    field::AssignedNative,
    instructions::{ArithInstructions, AssignmentInstructions},
    verifier::{
        utils::{mul_add, try_reduce},
        SelfEmulation,
    },
};

pub(crate) mod lookup;
pub(crate) mod permutation;
pub(crate) mod trash;

/// Function to evaluate expressions in-circuit.
pub(crate) fn eval_expression<S: SelfEmulation>(
    layouter: &mut impl Layouter<S::F>,
    scalar_chip: &S::ScalarChip,
    advice: &[AssignedNative<S::F>],   // advice evals
    fixed: &[AssignedNative<S::F>],    // fixed evals
    instance: &[AssignedNative<S::F>], // instance evals
    expr: &Expression<S::F>,
) -> Result<AssignedNative<S::F>, Error> { unreachable!() 




























}

pub(crate) fn compress_expressions<S: SelfEmulation>(
    layouter: &mut impl Layouter<S::F>,
    scalar_chip: &S::ScalarChip,
    advice_evals: &[AssignedNative<S::F>],
    fixed_evals: &[AssignedNative<S::F>],
    instance_evals: &[AssignedNative<S::F>],
    r: &AssignedNative<S::F>,
    expressions: &[Expression<S::F>],
) -> Result<AssignedNative<S::F>, Error> { unreachable!() 


















}
