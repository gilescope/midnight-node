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

use crate::ir_instructions::add::{add_incircuit, add_offcircuit};
use crate::ir_instructions::assign::assign_incircuit;
use crate::ir_instructions::assign_constant::assign_constant_incircuit;
use crate::ir_instructions::constrain_eq::{constrain_eq_incircuit, constrain_eq_offcircuit};
use crate::ir_instructions::ec_mul::{ec_mul_incircuit, ec_mul_offcircuit};
use crate::ir_instructions::encode::{
    decode_offcircuit, encode_incircuit, encode_offcircuit, jubjub_scalar_from_biguint,
    native_to_jubjub_scalar,
};
use crate::ir_instructions::eq::{test_eq_incircuit, test_eq_offcircuit};
use crate::ir_instructions::from_bytes::{from_bytes_incircuit, from_bytes_offcircuit};
use crate::ir_instructions::from_coordinates::{
    from_coordinates_incircuit, from_coordinates_offcircuit,
};
use crate::ir_instructions::into_coordinates::{
    into_coordinates_incircuit, into_coordinates_offcircuit,
};
use crate::ir_instructions::inv::{inv_incircuit, inv_offcircuit};
use crate::ir_instructions::mul::{mul_incircuit, mul_offcircuit};
use crate::ir_instructions::neg::{neg_incircuit, neg_offcircuit};
use crate::ir_instructions::select::{select_incircuit, select_offcircuit};
use crate::ir_instructions::to_bytes::{to_bytes_incircuit, to_bytes_offcircuit};
use crate::ir_types::{BYTES_PER_FIELD_ELEMENT, CircuitValue, IrType, IrValue, MAX_BYTES_LEN};

use super::ir::{Identifier, Instruction as I, IrSource, Operand};
use anyhow::{anyhow, bail};
use base_crypto::fab::{Alignment, AlignmentAtom, AlignmentSegment};
use base_crypto::repr::BinaryHashRepr;
use group::Group;
use midnight_circuits::instructions::{
    ArithInstructions, AssertionInstructions, AssignmentInstructions, BinaryInstructions,
    ControlFlowInstructions, ConversionInstructions, DecompositionInstructions,
    PublicInputInstructions, ZeroInstructions,
};
use midnight_circuits::types::{AssignedBit, AssignedByte, AssignedNative, InnerValue};
use midnight_curves::{JubjubSubgroup, curve25519, k256, p256};
use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::Error,
};
use midnight_zk_stdlib::{Relation, ZkStdLib, ZkStdLibArch};
use serialize::{Deserializable, Serializable, VecExt, tagged_deserialize};
use sha2::{Sha256, Sha512};
use sha3::{Digest, Keccak256};
use std::cmp::Ordering;
use std::collections::HashMap;
use transient_crypto::curve::outer;
use transient_crypto::curve::{FR_BITS, FR_BYTES_STORED, Fr};
use transient_crypto::fab::{AlignmentExt, ValueReprAlignedValue};
use transient_crypto::hash::{hash_to_curve, transient_commit, transient_hash};
use transient_crypto::proofs::{ProofPreimage, ProvingError};

/// The raw data prior to proving. Note that this should *not* be considered part of the public
/// API, and is subject to change at any time. It may be used in combination with
/// [`IrSource::prove_unchecked`] to test malicious prover behavior.
#[derive(Clone, Debug)]
#[allow(missing_docs)]
pub struct Preprocessed {
    pub memory: HashMap<Identifier, IrValue>,
    pub pis: Vec<outer::Scalar>,
    pub pi_skips: Vec<Option<usize>>,
    pub binding_input: outer::Scalar,
    pub comm_comm: Option<(outer::Scalar, outer::Scalar)>,
}







impl IrSource {
}

impl Relation for IrSource {
    type Instance = Vec<outer::Scalar>;
    type Witness = Preprocessed;
    type Error = midnight_proofs::plonk::Error;

    fn format_instance(
        instance: &Self::Instance,
    ) -> Result<Vec<outer::Scalar>, midnight_proofs::plonk::Error> { unreachable!() 

}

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
