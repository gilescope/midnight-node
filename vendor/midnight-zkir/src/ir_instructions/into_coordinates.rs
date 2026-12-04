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

use group::Group;
use midnight_circuits::{ecc::curves::CircuitCurve, instructions::EccInstructions};

use midnight_curves::{JubjubExtended, curve25519};
use midnight_proofs::{circuit::Layouter, plonk};
use midnight_zk_stdlib::ZkStdLib;
use transient_crypto::curve::Fr;

use crate::{
    ir_instructions::F,
    ir_types::{CircuitValue, IrValue},
};



#[cfg(test)]
mod tests {
    use midnight_curves::{JubjubSubgroup, curve25519, k256, p256};
    use rand_chacha::rand_core::OsRng;

    use super::*;

    #[test]
    fn test_coordinates() {
        use IrValue::*;

        let p = JubjubSubgroup::random(OsRng);
        let (x, y) = Into::<JubjubExtended>::into(p).coordinates().unwrap();
        assert_eq!(
            into_coordinates_offcircuit(&JubjubPoint(p)).unwrap(),
            (Native(Fr(x)), Native(Fr(y)))
        );

        let p = k256::K256::random(OsRng);
        let (x, y) = p.coordinates().unwrap();
        assert_eq!(
            into_coordinates_offcircuit(&Secp256k1Point(p)).unwrap(),
            (Secp256k1Base(x), Secp256k1Base(y))
        );

        // The Secp256k1 identity has no affine coordinates.
        assert!(into_coordinates_offcircuit(&Secp256k1Point(k256::K256::identity())).is_err());

        let p = p256::P256::random(OsRng);
        let (x, y) = p.coordinates().unwrap();
        assert_eq!(
            into_coordinates_offcircuit(&Secp256r1Point(p)).unwrap(),
            (Secp256r1Base(x), Secp256r1Base(y))
        );

        // The Secp256r1 identity has no affine coordinates.
        assert!(into_coordinates_offcircuit(&Secp256r1Point(p256::P256::identity())).is_err());

        let p = curve25519::Curve25519Subgroup::random(OsRng);
        let (x, y) = Into::<curve25519::Curve25519>::into(p).coordinates().unwrap();
        assert_eq!(
            into_coordinates_offcircuit(&Curve25519Point(p)).unwrap(),
            (Curve25519Base(x), Curve25519Base(y))
        );

        // Coordinate extraction on a scalar is unsupported.
        assert!(into_coordinates_offcircuit(&Native(Fr::from(1))).is_err());
    }
}
