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

//! A module for the in-circuit vanishing argument. This is the in-circuit
//! analog of file proofs/src/plonk/vanishing/verifier.rs.

use ff::Field;
use midnight_proofs::{circuit::Layouter, plonk::Error, poly::CommitmentLabel};

use crate::{
    field::AssignedNative,
    instructions::ArithInstructions,
    verifier::{
        kzg::VerifierQuery,
        msm::AssignedMsm,
        transcript_gadget::TranscriptGadget,
        utils::{mul_add, mul_bounded_scalars, try_reduce, AssignedBoundedScalar},
        SelfEmulation,
    },
};

#[derive(Clone, Debug)]
pub(crate) struct Committed<S: SelfEmulation> {
    random_poly_commitment: S::AssignedPoint,
}

#[derive(Clone, Debug)]
pub(crate) struct Constructed<S: SelfEmulation> {
    h_commitments: Vec<S::AssignedPoint>,
    random_poly_commitment: S::AssignedPoint,
}

#[derive(Clone, Debug)]
pub(crate) struct PartiallyEvaluated<S: SelfEmulation> {
    h_commitments: Vec<S::AssignedPoint>,
    random_poly_commitment: S::AssignedPoint,
    random_eval: AssignedNative<S::F>,
}

#[derive(Clone, Debug)]
pub(crate) struct Evaluated<S: SelfEmulation> {
    h_commitment: AssignedMsm<S>,
    random_poly_commitment: S::AssignedPoint,
    expected_h_eval: AssignedNative<S::F>,
    random_eval: AssignedNative<S::F>,
}

pub(crate) fn read_commitments_before_y<S: SelfEmulation>(
    layouter: &mut impl Layouter<S::F>,
    transcript_gadget: &mut TranscriptGadget<S>,
) -> Result<Committed<S>, Error> { unreachable!() 





}

impl<S: SelfEmulation> Committed<S> {
    pub(crate) fn read_commitment_after_y(
        self,
        layouter: &mut impl Layouter<S::F>,
        transcript_gadget: &mut TranscriptGadget<S>,
        quotient_poly_degree: usize,
    ) -> Result<Constructed<S>, Error> { unreachable!() 








}
}

impl<S: SelfEmulation> Constructed<S> {
    pub(crate) fn evaluate_after_x(
        self,
        layouter: &mut impl Layouter<S::F>,
        transcript_gadget: &mut TranscriptGadget<S>,
    ) -> Result<PartiallyEvaluated<S>, Error> { unreachable!() 







}
}

impl<S: SelfEmulation> PartiallyEvaluated<S> {
    pub(crate) fn verify(
        &self,
        layouter: &mut impl Layouter<S::F>,
        scalar_chip: &S::ScalarChip,
        expressions: &[AssignedNative<S::F>],
        y: &AssignedNative<S::F>,
        xn: &AssignedNative<S::F>,
        splitting_factor: &AssignedNative<S::F>,
    ) -> Result<Evaluated<S>, Error> { unreachable!() 
























}
}

impl<S: SelfEmulation> Evaluated<S> {
    pub(crate) fn queries(
        &self,
        one: &AssignedBoundedScalar<S::F>, // 1
        x: &AssignedNative<S::F>,          // evaluation point x
    ) -> Vec<VerifierQuery<S>> { unreachable!() 















}
}
