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

use group::cofactor::CofactorGroup;
use midnight_circuits::{ecc::curves::CircuitCurve, instructions::EccInstructions};

use midnight_curves::{JubjubExtended, JubjubSubgroup, curve25519, k256, p256};
use midnight_proofs::{circuit::Layouter, plonk};
use midnight_zk_stdlib::ZkStdLib;

use crate::{
    ir_instructions::F,
    ir_types::{CircuitValue, IrValue},
};

/// Constructs (off-circuit) a point from a pair of affine coordinates `(x, y)`.
/// Supported on:
///   - `(Native, Native)` -> `JubjubPoint`
///   - `(Secp256k1Base, Secp256k1Base)` -> `Secp256k1Point`
///   - `(Secp256r1Base, Secp256r1Base)` -> `Secp256r1Point`
///   - `(Curve25519Base, Curve25519Base)` -> `Curve25519Point`
///
/// NB: In Weierstrass curves, the identity point cannot be constructed through
/// this function.
///
/// # Errors
///
/// Errors if the inputs are of the supported types, declared above.
pub fn from_coordinates_offcircuit(x: &IrValue, y: &IrValue) -> Result<IrValue, anyhow::Error> { unreachable!() 

































}

/// Constructs (in-circuit) a point from a pair of affine coordinates `(x, y)`.
/// Supported on:
///   - `(Native, Native)` -> `JubjubPoint`
///   - `(Secp256k1Base, Secp256k1Base)` -> `Secp256k1Point`
///   - `(Secp256r1Base, Secp256r1Base)` -> `Secp256r1Point`
///   - `(Curve25519Base, Curve25519Base)` -> `Curve25519Point`
///
/// NB: In Weierstrass curves, the identity point cannot be constructed through
/// this function.
///
/// # Errors
///
/// Errors if the inputs are of the supported types, declared above.
pub fn from_coordinates_incircuit(
    std_lib: &ZkStdLib,
    layouter: &mut impl Layouter<F>,
    x: &CircuitValue,
    y: &CircuitValue,
) -> Result<CircuitValue, plonk::Error> { unreachable!() 




























}

#[cfg(test)]
mod tests {
    use group::Group;
    use midnight_curves::{JubjubSubgroup, curve25519, k256, p256};
    use rand_chacha::rand_core::OsRng;
    use transient_crypto::curve::Fr;

    use super::*;

    #[test]
    fn test_coordinates() {
        use IrValue::*;

        let p = JubjubSubgroup::random(OsRng);
        let (x, y) = Into::<JubjubExtended>::into(p).coordinates().unwrap();
        assert_eq!(
            from_coordinates_offcircuit(&Native(Fr(x)), &Native(Fr(y))).unwrap(),
            JubjubPoint(p)
        );

        let p = k256::K256::random(OsRng);
        let (x, y) = p.coordinates().unwrap();
        assert_eq!(
            from_coordinates_offcircuit(&Secp256k1Base(x), &Secp256k1Base(y)).unwrap(),
            Secp256k1Point(p)
        );

        assert!(from_coordinates_offcircuit(&Native(0.into()), &Secp256k1Base(y)).is_err());
        assert!(from_coordinates_offcircuit(&Native(0.into()), &Native(0.into())).is_err());

        let p = p256::P256::random(OsRng);
        let (x, y) = p.coordinates().unwrap();
        assert_eq!(
            from_coordinates_offcircuit(&Secp256r1Base(x), &Secp256r1Base(y)).unwrap(),
            Secp256r1Point(p)
        );

        // (x, y) not on the Secp256r1 curve.
        assert!(from_coordinates_offcircuit(&Secp256r1Base(x), &Secp256r1Base(x)).is_err());

        let p = curve25519::Curve25519Subgroup::random(OsRng);
        let (x, y) = Into::<curve25519::Curve25519>::into(p).coordinates().unwrap();
        assert_eq!(
            from_coordinates_offcircuit(&Curve25519Base(x), &Curve25519Base(y)).unwrap(),
            Curve25519Point(p)
        );

        // (x, y) not on the Curve25519 curve.
        assert!(from_coordinates_offcircuit(&Curve25519Base(x), &Curve25519Base(x)).is_err());
    }
}
