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

//! A module for the in-circuit permutation argument. It is the in-circuit
//! analog of file proofs/src/plonk/permutation/verifier.rs.
//!
//! The "expressions" part is dealt with in our `expressions/` directory.

use midnight_proofs::{
    circuit::Layouter,
    plonk::{ConstraintSystem, Error},
};

use crate::{
    field::AssignedNative,
    verifier::{
        kzg::VerifierQuery, transcript_gadget::TranscriptGadget, utils::AssignedBoundedScalar,
        SelfEmulation,
    },
};

#[derive(Clone, Debug)]
pub(crate) struct Committed<S: SelfEmulation> {
    permutation_product_commitments: Vec<S::AssignedPoint>,
}

#[derive(Clone, Debug)]
pub(crate) struct EvaluatedSet<S: SelfEmulation> {
    permutation_product_commitment: S::AssignedPoint,
    pub(crate) permutation_product_eval: AssignedNative<S::F>,
    pub(crate) permutation_product_next_eval: AssignedNative<S::F>,
    pub(crate) permutation_product_last_eval: Option<AssignedNative<S::F>>,
}

#[derive(Clone, Debug)]
pub(crate) struct CommonEvaluated<S: SelfEmulation> {
    pub(crate) permutation_evals: Vec<AssignedNative<S::F>>,
}

#[derive(Clone, Debug)]
pub(crate) struct Evaluated<S: SelfEmulation> {
    pub(crate) sets: Vec<EvaluatedSet<S>>,
}





































impl<S: SelfEmulation> Committed<S> {
    pub(crate) fn evaluate(
        self,
        layouter: &mut impl Layouter<S::F>,
        transcript_gadget: &mut TranscriptGadget<S>,
    ) -> Result<Evaluated<S>, Error> { unreachable!() 






















}
}

// "expressions" is implemented in `expressions/permutation.rs`

impl<S: SelfEmulation> Evaluated<S> {
    




































}

impl<S: SelfEmulation> CommonEvaluated<S> {
    
















}
