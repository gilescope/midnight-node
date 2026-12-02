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

use crate::ir::{IrMinorVersion, OldIrSource};

use super::ir::{Instruction as I, IrSource};
use anyhow::{anyhow, bail};
use base_crypto::fab::{Alignment, AlignmentAtom, AlignmentSegment};
use base_crypto::hash::persistent_hash;
use base_crypto::repr::BinaryHashRepr;
use group::{Group, ff::Field};
use midnight_circuits::instructions::{
    ArithInstructions, AssertionInstructions, AssignmentInstructions, BinaryInstructions,
    ControlFlowInstructions, ConversionInstructions, DecompositionInstructions, EccInstructions,
    EqualityInstructions, PublicInputInstructions, RangeCheckInstructions, ZeroInstructions,
};
use midnight_circuits::types::{
    AssignedBit, AssignedByte, AssignedNative, AssignedNativePoint, InnerValue,
};
use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::Error,
};
use midnight_zk_stdlib::{Relation, ZkStdLib, ZkStdLibArch};
use num_bigint::BigUint;
use serialize::{Deserializable, Serializable, VecExt, tagged_deserialize, tagged_serialize};
use std::cmp::Ordering;
use std::io::Read;
use transient_crypto::curve::EmbeddedGroupAffine;
use transient_crypto::curve::{FR_BITS, FR_BYTES_STORED, Fr};
use transient_crypto::curve::{embedded, outer};
use transient_crypto::fab::{AlignmentExt, ValueReprAlignedValue};
use transient_crypto::hash::{hash_to_curve, transient_commit, transient_hash};
use transient_crypto::proofs::{ProofPreimage, ProvingError};
use transient_crypto::repr::FieldRepr;

/// The raw data prior to proving. Note that this should *not* be considered part of the public
/// API, and is subject to change at any time. It may be used in combination with
/// [`IrSource::prove_unchecked`] to test malicious prover behavior.
#[derive(Clone, Debug)]
#[allow(missing_docs)]
pub struct Preprocessed {
    pub memory: Vec<outer::Scalar>,
    pub pis: Vec<outer::Scalar>,
    pub pi_skips: Vec<Option<usize>>,
    pub binding_input: outer::Scalar,
    pub comm_comm: Option<(outer::Scalar, outer::Scalar)>,
}

fn lnot(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<outer::Scalar>,
    a: &AssignedNative<outer::Scalar>,
) -> Result<AssignedNative<outer::Scalar>, Error> { unreachable!() 


}

fn fab_decode_to_bytes(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<outer::Scalar>,
    align: &Alignment,
    mut inputs: &[AssignedNative<outer::Scalar>],
) -> Result<Vec<AssignedByte<outer::Scalar>>, Error> { unreachable!() 













}

fn fab_decode_to_bytes_inner(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<outer::Scalar>,
    align: &Alignment,
    inputs: &mut &[AssignedNative<outer::Scalar>],
    res: &mut Vec<AssignedByte<outer::Scalar>>,
) -> Result<AssignedNative<outer::Scalar>, Error> { unreachable!() 
















}

fn fab_decode_to_bytes_atom(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<outer::Scalar>,
    align: &AlignmentAtom,
    inputs: &mut &[AssignedNative<outer::Scalar>],
    res: &mut Vec<AssignedByte<outer::Scalar>>,
) -> Result<(), Error> { unreachable!() 
















































}

fn assemble_bytes(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<outer::Scalar>,
    bytes: &[AssignedByte<outer::Scalar>],
) -> Result<AssignedNative<outer::Scalar>, Error> { unreachable!() 















}

// `x`/`y` replace the deprecated coordinate getters, but may not keep the
// verifier keys of deployed circuits.
#[allow(deprecated)]
fn ecc_from_parts(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<outer::Scalar>,
    x: &AssignedNative<outer::Scalar>,
    y: &AssignedNative<outer::Scalar>,
) -> Result<AssignedNativePoint<embedded::AffineExtended>, Error> { unreachable!() 












}

impl IrSource {
    /// Performs a non-ZK run of a circuit, to ensure that constraints hold, and
    /// to produce a public input vector, and public input skip information.
    pub(crate) fn preprocess(
        &self,
        preimage: &ProofPreimage,
    ) -> Result<Preprocessed, ProvingError> { unreachable!() 




































































































































































































































































































}
}

impl Relation for IrSource {
    type Instance = Vec<outer::Scalar>;

    type Witness = Preprocessed;

    type Error = Error;

    fn format_instance(
        instance: &Self::Instance,
    ) -> Result<Vec<outer::Scalar>, midnight_proofs::plonk::Error> { unreachable!() 

}

    // `x`/`y` replace the deprecated coordinate getters, but may not keep the
    // verifier keys of deployed circuits.
    #[allow(deprecated)]
    fn circuit(
        &self,
        std: &ZkStdLib,
        layouter: &mut impl Layouter<outer::Scalar>,
        _instance: Value<Self::Instance>,
        witness: Value<Self::Witness>,
    ) -> Result<(), Error> { unreachable!() 

















































































































































































































































































































}

    fn used_chips(&self) -> ZkStdLibArch { unreachable!() 










































}

    fn write_relation<W: std::io::Write>(&self, writer: &mut W) -> std::io::Result<()> { unreachable!() 











}

    fn read_relation<R: std::io::Read>(reader: &mut R) -> std::io::Result<Self> { unreachable!() 









}
}
