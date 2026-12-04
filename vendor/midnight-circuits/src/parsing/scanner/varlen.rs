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

//! Variable-length vector type for scanner operations.

use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::Error,
};

use super::ScannerChip;
use crate::{
    field::{native::AssignedBit, AssignedNative},
    instructions::{
        AssignmentInstructions, ControlFlowInstructions, UnsafeConversionInstructions,
        VectorInstructions,
    },
    types::{AssignedByte, AssignedVector},
    CircuitField,
};

/// A [`ScannerVec`] is built from an [`AssignedVector`] of [`AssignedByte`]s
/// with the following guarantees enforced in-circuit:
///
///  - **Payload elements are range-checked** to `[0, 255]` (they originate from
///    [`AssignedByte`]s).
///  - **Filler elements are constrained to 256** ([`ALPHABET_MAX_SIZE`]),
///    making them unmatchable in substring lookup arguments.
///  - **Padding flags and limits are cached** and available at no extra cost
///    after construction.
///
/// The chunk size `A` of the source [`AssignedVector`] determines filler
/// placement and is preserved in the type.
///
/// These properties make [`ScannerVec`] safe for use in both automaton parsing
/// ([`ScannerChip::parse_varlen`](super::ScannerChip::parse_varlen)) and
/// variable-length substring checks
/// ([`ScannerChip::check_bytes_varlen`](super::ScannerChip::check_bytes_varlen)).
#[derive(Debug, Clone)]
pub struct ScannerVec<F: CircuitField, const M: usize, const A: usize> {
    /// The effective length of the payload (constrained during construction).
    length: AssignedNative<F>,
    /// Buffer with filler positions constrained to 256. Boxed to keep
    /// large buffers off the stack.
    pub(crate) buffer: Box<[AssignedNative<F>; M]>,
    /// (start, end) positions of the payload in the buffer.
    pub(crate) limits: (AssignedNative<F>, AssignedNative<F>),
    /// Per-element padding flags (1 = filler, 0 = payload). Boxed to
    /// keep large buffers off the stack.
    pub(crate) padding_flags: Box<[AssignedBit<F>; M]>,
}

impl<F: CircuitField, const M: usize, const A: usize> ScannerVec<F, M, A> {


}

impl<F: CircuitField, const M: usize, const A: usize> From<ScannerVec<F, M, A>>
    for AssignedVector<F, AssignedNative<F>, M, A>
{
    fn from(value: ScannerVec<F, M, A>) -> Self { unreachable!() 




}
}

impl<F> ScannerChip<F>
where
    F: CircuitField + Ord,
{


}
