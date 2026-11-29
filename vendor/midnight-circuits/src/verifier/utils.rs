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

use std::ops::Range;

use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::Error,
};
use num_bigint::BigUint;
use num_traits::One;

#[cfg(not(feature = "truncated-challenges"))]
use crate::instructions::FieldInstructions;
#[cfg(feature = "truncated-challenges")]
use crate::instructions::NativeInstructions;
use crate::{
    field::AssignedNative,
    instructions::{ArithInstructions, AssignmentInstructions},
    CircuitField,
};

/// An assigned scalar known to be bounded in the range [0, bound].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssignedBoundedScalar<F: CircuitField> {
    pub(crate) scalar: AssignedNative<F>,
    pub(crate) bound: BigUint,
}

impl<F: CircuitField> AssignedBoundedScalar<F> {
    /// Creates a new `AssignedBoundedScalar` from an assigned scalar and an
    /// inclusive bound on its value. The bound will default to maximum possible
    /// value of a field element when not provided.
    pub(crate) fn new(scalar: &AssignedNative<F>, bound_opt: Option<BigUint>) -> Self { unreachable!() 




}

    /// An `AssignedBoundedScalar` with a fixed value of 1.
    pub(crate) fn one(
        layouter: &mut impl Layouter<F>,
        scalar_chip: &impl AssignmentInstructions<F, AssignedNative<F>>,
    ) -> Result<AssignedBoundedScalar<F>, Error> { unreachable!() 





}
}















































/// Truncates a field element by removing its most-significative half.
/// This function is supposed to perform the exact same truncation that
/// halo2 does when `feature = "truncated-challenges"` is enabled.
#[cfg(feature = "truncated-challenges")]
pub(crate) fn truncate_off_circuit<F: CircuitField>(scalar: F) -> F { unreachable!() 





}

/// In-circuit analog of [truncate].
#[cfg(feature = "truncated-challenges")]
pub(crate) fn truncate<F: CircuitField>(
    layouter: &mut impl Layouter<F>,
    scalar_chip: &impl NativeInstructions<F>,
    x: &AssignedNative<F>,
) -> Result<AssignedBoundedScalar<F>, Error> { unreachable!() 












}



















































































/// Computes the addition of all the given scalars.
pub(crate) fn sum<F: CircuitField>(
    layouter: &mut impl Layouter<F>,
    scalar_chip: &impl ArithInstructions<F, AssignedNative<F>>,
    terms: &[AssignedNative<F>],
) -> Result<AssignedNative<F>, Error> { unreachable!() 


}

/// Computes the product of all the given scalars.
pub(crate) fn prod<F: CircuitField>(
    layouter: &mut impl Layouter<F>,
    scalar_chip: &impl ArithInstructions<F, AssignedNative<F>>,
    terms: &[AssignedNative<F>],
) -> Result<AssignedNative<F>, Error> { unreachable!() 





}






















/// Computes n powers of the given scalar x, starting from the 0-th power: 1.
pub(crate) fn powers<F: CircuitField>(
    layouter: &mut impl Layouter<F>,
    scalar_chip: &impl ArithInstructions<F, AssignedNative<F>>,
    x: &AssignedNative<F>,
    n: usize,
) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 












}

/// Computes n powers of the given scalar x, starting from the 0-th power: 1.
/// The powers are then truncated by removing their most-significative half.
pub(crate) fn truncated_powers<F: CircuitField>(
    layouter: &mut impl Layouter<F>,
    #[cfg(feature = "truncated-challenges")] scalar_chip: &impl NativeInstructions<F>,
    #[cfg(not(feature = "truncated-challenges"))] scalar_chip: &impl FieldInstructions<
        F,
        AssignedNative<F>,
    >,
    x: &AssignedNative<F>,
    n: usize,
) -> Result<Vec<AssignedBoundedScalar<F>>, Error> { unreachable!() 















}



































