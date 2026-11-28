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

//! A module for the in-circuit permutation argument identities (expressions).
//! This is the in-circuit analog of the expressions from file
//! proofs/src/plonk/permutation/verifier.rs.

use ff::{Field, PrimeField};
use midnight_proofs::{
    circuit::Layouter,
    plonk::{Any, Column, ColumnType, ConstraintSystem, Error},
    poly::Rotation,
};

use crate::{
    field::AssignedNative,
    instructions::ArithInstructions,
    verifier::{
        permutation::{CommonEvaluated, Evaluated},
        SelfEmulation,
    },
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn permutation_expressions<S: SelfEmulation>(
    layouter: &mut impl Layouter<S::F>,
    scalar_chip: &S::ScalarChip,
    cs: &ConstraintSystem<S::F>,
    permutation_evals: &Evaluated<S>,
    permutations_common: &CommonEvaluated<S>,
    advice_evals: &[AssignedNative<S::F>],
    fixed_evals: &[AssignedNative<S::F>],
    instance_evals: &[AssignedNative<S::F>],
    l_0: &AssignedNative<S::F>,
    l_last: &AssignedNative<S::F>,
    l_blind: &AssignedNative<S::F>,
    beta: &AssignedNative<S::F>,
    gamma: &AssignedNative<S::F>,
    x: &AssignedNative<S::F>,
) -> Result<Vec<AssignedNative<S::F>>, Error> { unreachable!() 











































































































































}

fn get_query_index<C: ColumnType>(column: Column<Any>, queries: &[(Column<C>, Rotation)]) -> usize
where
    Column<C>: TryFrom<Column<Any>>,
    <Column<C> as TryFrom<Column<Any>>>::Error: std::fmt::Debug,
{ unreachable!() 






}
