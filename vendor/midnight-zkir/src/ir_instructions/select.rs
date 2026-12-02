// This file is part of midnight-ledger.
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

use midnight_circuits::instructions::ControlFlowInstructions;
use midnight_circuits::types::AssignedBit;
use midnight_proofs::{circuit::Layouter, plonk};
use midnight_zk_stdlib::ZkStdLib;

use crate::{
    ir_instructions::F,
    ir_types::{CircuitValue, IrValue},
};

/// Conditionally selects off-circuit between two values.
/// If `bit` is true, returns `a`; otherwise returns `b`.
///
/// Supported on:
///   - `Native`
///   - `Bool`
///   - `Byte`
///   - `JubjubPoint`
///   - `JubjubScalar`
///   - `Secp256k1Point`
///   - `Secp256k1Base`
///   - `Secp256k1Scalar`
///   - `Secp256r1Point`
///   - `Secp256r1Base`
///   - `Secp256r1Scalar`
///   - `Curve25519Point`
///   - `Curve25519Base`
///   - `Curve25519Scalar`
///
/// # Errors
///
/// Returns an error if `a` and `b` do not have the same type.
pub fn select_offcircuit(bit: bool, a: &IrValue, b: &IrValue) -> Result<IrValue, anyhow::Error> { unreachable!() 








}

/// Conditionally selects in-circuit between two values.
/// If `bit` is true, returns `a`; otherwise returns `b`.
///
/// Supported on:
///   - `Native`
///   - `Bool`
///   - `Byte`
///   - `JubjubPoint`
///   - `JubjubScalar`
///   - `Secp256k1Point`
///   - `Secp256k1Base`
///   - `Secp256k1Scalar`
///   - `Secp256r1Point`
///   - `Secp256r1Base`
///   - `Secp256r1Scalar`
///   - `Curve25519Point`
///   - `Curve25519Base`
///   - `Curve25519Scalar`
///
/// # Errors
///
/// This function results in an error if the input types are not supported.
pub fn select_incircuit(
    std_lib: &ZkStdLib,
    layouter: &mut impl Layouter<F>,
    bit: &AssignedBit<F>,
    a: &CircuitValue,
    b: &CircuitValue,
) -> Result<CircuitValue, plonk::Error> { unreachable!() 














































}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_offcircuit_behavior() {
        use IrValue::*;

        // `bit == true` returns `a`, `bit == false` returns `b`.
        assert_eq!(
            select_offcircuit(true, &Bool(true), &Bool(false)).unwrap(),
            Bool(true)
        );
        assert_eq!(
            select_offcircuit(false, &Bool(true), &Bool(false)).unwrap(),
            Bool(false)
        );

        assert_eq!(
            select_offcircuit(true, &Byte(1), &Byte(2)).unwrap(),
            Byte(1)
        );
        assert_eq!(
            select_offcircuit(false, &Byte(1), &Byte(2)).unwrap(),
            Byte(2)
        );

        // Mismatched operand types are rejected.
        assert!(select_offcircuit(true, &Bool(true), &Native(1.into())).is_err());
        assert!(select_offcircuit(true, &Byte(1), &Bool(true)).is_err());
    }
}
