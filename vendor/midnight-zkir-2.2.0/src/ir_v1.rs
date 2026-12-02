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

//! Compatibility layer for the v1 (zk-stdlib v1) pipeline.
//!
//! This module implements [`midnight_zk_stdlib_v1::Relation`] directly on
//! [`IrSource`] so that v1 zk-stdlib functions (prove, keygen, etc.) can work
//! with it without depending on `zkir-old`. The v1 circuit types (from
//! `midnight-circuits` v6, `midnight-proofs` v0.7) differ from the v2 types
//! at the Rust type level even though the underlying field elements are
//! identical, so scalar conversions go through `to_bytes_le()` / `from_bytes_le()`.
//!
//! This module also provides adapter types and helper functions for bridging
//! the current (v2) proving/verification types to the v1 pipeline.

use base_crypto::fab::{Alignment, AlignmentAtom, AlignmentSegment};
use group::Group;
use midnight_circuits_v1::instructions::{
    ArithInstructions, AssertionInstructions, AssignmentInstructions, BinaryInstructions,
    ControlFlowInstructions, ConversionInstructions, DecompositionInstructions, EccInstructions,
    EqualityInstructions, PublicInputInstructions, ZeroInstructions,
};
use midnight_circuits_v1::types::{AssignedBit, AssignedByte, AssignedNative, AssignedNativePoint};
use midnight_proofs_v1::{
    circuit::{Layouter, Value},
    plonk::Error,
};
use midnight_zk_stdlib_v1::{Relation, ZkStdLib, ZkStdLibArch};
use serialize::{Deserializable, Serializable, Tagged, VecExt, peek_tag};
use std::io::{self, Read, Seek};
use transient_crypto::curve::{FR_BITS, FR_BYTES_STORED};
use transient_crypto::fab::AlignmentExt;

use super::ir::{Instruction as I, IrSource};

/// The old outer scalar type, from midnight-curves v0.2 (via transient-crypto-old).
type OldScalar = transient_crypto_old::curve::outer::Scalar;

/// The old embedded affine type.
type OldEmbeddedAffineExt = transient_crypto_old::curve::embedded::AffineExtended;

/// The old embedded affine (non-extended).
type OldEmbeddedAffine = transient_crypto_old::curve::embedded::Affine;

/// Converts a current outer scalar to the old (v1) outer scalar.
/// Both are BLS12-381 Fq with identical byte representations.
fn cvt(s: transient_crypto::curve::outer::Scalar) -> OldScalar { unreachable!() 

}

/// The v1 preprocessed witness data, using old scalar types.
#[derive(Clone, Debug)]
pub struct V1Preprocessed {
    pub memory: Vec<OldScalar>,
    pub pis: Vec<OldScalar>,
    pub pi_skips: Vec<Option<usize>>,
    pub binding_input: OldScalar,
    pub comm_comm: Option<(OldScalar, OldScalar)>,
}

impl V1Preprocessed {
    /// Converts from the current `Preprocessed` type.
    pub fn from_current(p: &super::ir_vm::Preprocessed) -> Self { unreachable!() 







}
}

// --- v1 circuit helpers (using old types) ---

fn v1_lnot(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<OldScalar>,
    a: &AssignedNative<OldScalar>,
) -> Result<AssignedNative<OldScalar>, Error> { unreachable!() 


}

fn v1_fab_decode_to_bytes(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<OldScalar>,
    align: &Alignment,
    mut inputs: &[AssignedNative<OldScalar>],
) -> Result<Vec<AssignedByte<OldScalar>>, Error> { unreachable!() 



}

fn v1_fab_decode_to_bytes_inner(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<OldScalar>,
    align: &Alignment,
    inputs: &mut &[AssignedNative<OldScalar>],
    res: &mut Vec<AssignedByte<OldScalar>>,
) -> Result<AssignedNative<OldScalar>, Error> { unreachable!() 















}

fn v1_fab_decode_to_bytes_atom(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<OldScalar>,
    align: &AlignmentAtom,
    inputs: &mut &[AssignedNative<OldScalar>],
    res: &mut Vec<AssignedByte<OldScalar>>,
) -> Result<(), Error> { unreachable!() 











































}

fn v1_assemble_bytes(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<OldScalar>,
    bytes: &[AssignedByte<OldScalar>],
) -> Result<AssignedNative<OldScalar>, Error> { unreachable!() 

















}

fn v1_ecc_from_parts(
    std: &ZkStdLib,
    layouter: &mut impl Layouter<OldScalar>,
    x: &AssignedNative<OldScalar>,
    y: &AssignedNative<OldScalar>,
) -> Result<AssignedNativePoint<OldEmbeddedAffineExt>, Error> { unreachable!() 














}

// --- v1 Relation impl ---

impl Relation for IrSource {
    type Instance = Vec<OldScalar>;

    type Witness = V1Preprocessed;

    fn format_instance(
        instance: &Self::Instance,
    ) -> Result<Vec<OldScalar>, midnight_proofs_v1::plonk::Error> { unreachable!() 

}

    fn circuit(
        &self,
        std: &ZkStdLib,
        layouter: &mut impl Layouter<OldScalar>,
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

type OldProvingError = transient_crypto_old::proofs::ProvingError;

/// Converts an old `ProofPreimage` to the current type for use with `IrSource::preprocess`.
fn preimage_from_v1(
    p: &transient_crypto_old::proofs::ProofPreimage,
) -> transient_crypto::proofs::ProofPreimage { unreachable!() 


























}

// --- Old Zkir impl (v1 pipeline) ---

#[derive(Serializable)]
#[tag = "prover-key[v7](ir-source[v2])"]
struct FacadeProverKey(Vec<u8>);

impl transient_crypto_old::proofs::Zkir for IrSource {
    fn check(
        &self,
        preimage: &transient_crypto_old::proofs::ProofPreimage,
    ) -> Result<Vec<Option<usize>>, OldProvingError> { unreachable!() 


}

    async fn prove(
        &self,
        rng: impl rand::Rng + rand::CryptoRng,
        params: &impl transient_crypto_old::proofs::ParamsProverProvider,
        pk: transient_crypto_old::proofs::ProverKey<Self>,
        preimage: &transient_crypto_old::proofs::ProofPreimage,
    ) -> Result<
        (
            transient_crypto_old::proofs::Proof,
            Vec<transient_crypto_old::curve::Fr>,
            Vec<Option<usize>>,
        ),
        OldProvingError,
    > { unreachable!() 
































}

    fn load_ir_from_tagged(reader: impl Read + Seek) -> io::Result<Self> { unreachable!() 

}

    fn load_prover_key_from_tagged(
        mut reader: impl Read + Seek,
    ) -> io::Result<transient_crypto_old::proofs::ProverKey<Self>> { unreachable!() 






















}
}

// --- Adapters for bridging current types to the v1 pipeline ---

/// Converts a current `ProofPreimage` into a v1 `ProofPreimage`.
pub fn preimage_to_v1(
    p: &transient_crypto::proofs::ProofPreimage,
) -> transient_crypto_old::proofs::ProofPreimage { unreachable!() 


























}

/// Adapter: current `ParamsProverProvider` → v1 `ParamsProverProvider`.
pub struct V1Params<'a, P: transient_crypto::proofs::ParamsProverProvider>(pub &'a P);

impl<P: transient_crypto::proofs::ParamsProverProvider>
    transient_crypto_old::proofs::ParamsProverProvider for V1Params<'_, P>
{
    async fn get_params(
        &self,
        k: u8,
    ) -> std::io::Result<transient_crypto_old::proofs::ParamsProver> { unreachable!() 








}
}
