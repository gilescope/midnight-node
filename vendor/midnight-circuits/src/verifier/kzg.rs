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

//! Multiopen argument for GWC version of the KZG commitment scheme.
//!
//! This file provides the in-circuit version of the KZG multiopen argument from
//! halo2. In particular, we try to follow the exact same structure used in
//! halo2, concretely in halo2 files:
//!  - src/poly/kzg/utils.rs,
//!  - src/poly/query.rs
//!  - src/utils/arithmetic.rs
//!  - src/poly/kzg/mod.rs

use std::{
    collections::{BTreeSet, HashMap},
    fmt::Debug,
};

use ff::Field;
use midnight_proofs::{circuit::Layouter, plonk::Error, poly::CommitmentLabel};

#[cfg(feature = "truncated-challenges")]
use crate::verifier::utils::truncate;
use crate::{
    field::AssignedNative,
    instructions::{ArithInstructions, AssignmentInstructions},
    verifier::{
        msm::AssignedMsm,
        transcript_gadget::TranscriptGadget,
        utils::{
            evaluate_interpolated_polynomial, inner_product, mul_add, truncated_powers,
            AssignedBoundedScalar,
        },
        AssignedAccumulator, SelfEmulation,
    },
    CircuitField,
};

// -------------------------------
// See halo2 src/poly/kzg/utils.rs
// -------------------------------

#[derive(Clone, Debug)]
pub(crate) struct CommitmentData<S: SelfEmulation> {
    commitment: AssignedMsm<S>,
    set_index: usize,
    point_indices: Vec<usize>,
    evals: Vec<AssignedNative<S::F>>,
}

impl<S: SelfEmulation> CommitmentData<S> {
    fn new(commitment: AssignedMsm<S>) -> Self { unreachable!() 






}
}

type IntermediateSets<S> = (
    Vec<CommitmentData<S>>,
    Vec<Vec<AssignedNative<<S as SelfEmulation>::F>>>,
);

fn construct_intermediate_sets<S: SelfEmulation, I>(
    queries: I,
    default_eval: AssignedNative<S::F>,
) -> Result<IntermediateSets<S>, Error>
where
    I: IntoIterator<Item = VerifierQuery<S>> + Clone,
{ unreachable!() 











































































































}

// ---------------------------
// See halo2 src/poly/query.rs
// ---------------------------

#[derive(Clone, Debug)]
/// Structure to store a VerifierQuery.
pub(crate) struct VerifierQuery<S: SelfEmulation> {
    /// Point at which polynomial is queried.
    point: AssignedNative<S::F>,
    /// Optional label identifying the commitment in this query.
    label: CommitmentLabel,
    /// Commitment to the polynomial.
    commitment: AssignedMsm<S>,
    /// Evaluation of polynomial at query point.
    eval: AssignedNative<S::F>,
}

impl<S: SelfEmulation> VerifierQuery<S> {
    /// Create a verifier query on a commitment.
    /// This function requires an assigned bounded scalar of one as input.
    pub(crate) fn new(
        one: &AssignedBoundedScalar<S::F>,
        point: &AssignedNative<S::F>,
        label: CommitmentLabel,
        commitment: &S::AssignedPoint,
        eval: &AssignedNative<S::F>,
    ) -> Self { unreachable!() 






}

    /// Create a verifier query on a commitment (represented as an MSM).
    pub(crate) fn new_from_msm(
        point: &AssignedNative<S::F>,
        label: CommitmentLabel,
        commitment: &AssignedMsm<S>,
        eval: &AssignedNative<S::F>,
    ) -> Self { unreachable!() 






}

    /// Create a verifier query on a fixed commitment (given its name).
    /// This function requires an assigned bounded scalar of one as input.
    pub(crate) fn new_fixed(
        one: &AssignedBoundedScalar<S::F>,
        point: &AssignedNative<S::F>,
        label: CommitmentLabel,
        commitment_name: &str,
        eval: &AssignedNative<S::F>,
    ) -> Self { unreachable!() 






}

    fn get_point(&self) -> AssignedNative<S::F> { unreachable!() 

}

    fn get_eval(&self) -> AssignedNative<S::F> { unreachable!() 

}

    fn get_commitment(&self) -> AssignedMsm<S> { unreachable!() 

}

    #[allow(dead_code)]
    // Neither this function nor the commitment labels on verifier
    // queries are currently needed, but we keep them for consistency
    // with the `proofs/` implementation and for potential future use.
    fn get_label(&self) -> &CommitmentLabel { unreachable!() 

}
}

// ---------------------------------
// See halo2 src/utils/arithmetic.rs
// ---------------------------------

fn msm_inner_product<S: SelfEmulation>(
    layouter: &mut impl Layouter<S::F>,
    scalar_chip: &S::ScalarChip,
    msms: &[AssignedMsm<S>],
    scalars: &[AssignedBoundedScalar<S::F>],
) -> Result<AssignedMsm<S>, Error> { unreachable!() 







}

/// Computes the inner product of a set of polynomial evaluations and a set of
/// scalar values. This function computes the weighted sum of polynomial
/// evaluations. Each vector in `evals_set` is multiplied element-wise by a
/// corresponding scalar from `scalars`, and the results are accumulated
/// into a single vector.
fn evals_inner_product<F: CircuitField>(
    layouter: &mut impl Layouter<F>,
    scalar_chip: &impl ArithInstructions<F, AssignedNative<F>>,
    evals_set: &[Vec<AssignedNative<F>>],
    scalars: &[AssignedBoundedScalar<F>],
) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 









}

// -----------------------------
// See halo2 src/poly/kzg/mod.rs
// -----------------------------

/// Verifies a bunch of KZG queries in a multi-open argument.
/// The resulting accumulator satisfies the invariant iff all queries are valid.
pub(crate) fn multi_prepare<I, S: SelfEmulation>(
    layouter: &mut impl Layouter<S::F>,
    #[cfg(feature = "truncated-challenges")] curve_chip: &S::CurveChip,
    scalar_chip: &S::ScalarChip,
    transcript_gadget: &mut TranscriptGadget<S>,
    queries: I,
) -> Result<AssignedAccumulator<S>, Error>
where
    I: IntoIterator<Item = VerifierQuery<S>> + Clone,
{ unreachable!() 










































































































































}
