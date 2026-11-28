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

use midnight_proofs::{circuit::Layouter, plonk::Error};
use num_bigint::BigUint;

use super::{
    constants::{PoseidonField, RATE},
    AssignedRegister, PoseidonChip,
};
use crate::{
    field::{decomposition::chip::P2RDecompositionChip, NativeChip, NativeGadget},
    hash::poseidon::{constants::WIDTH, PoseidonState},
    instructions::{
        hash::{HashCPU, VarHashInstructions},
        ArithInstructions, AssignmentInstructions, BinaryInstructions, ControlFlowInstructions,
        DivisionInstructions, EqualityInstructions, RangeCheckInstructions, SpongeCPU,
        ZeroInstructions,
    },
    types::{AssignedBit, AssignedNative, AssignedVector},
};

type NG<F> = NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>>;

/// Gadget for variable-length Poseidon operations.
#[derive(Clone, Debug)]
pub struct VarLenPoseidonGadget<F: PoseidonField> {
    poseidon_chip: PoseidonChip<F>,
    native_gadget: NG<F>,
}

impl<F: PoseidonField> VarLenPoseidonGadget<F> {
    /// Create a new variable-length Poseidon gadget from its dependencies.
    pub fn new(poseidon_chip: &PoseidonChip<F>, native_gadget: &NG<F>) -> Self { unreachable!() 




}
}

// Inherit SpongeCPU trait from PoseidonChip.
impl<F: PoseidonField> SpongeCPU<F, F> for VarLenPoseidonGadget<F> {
    type StateCPU = PoseidonState<F>;

    fn init(input_len: Option<usize>) -> Self::StateCPU { unreachable!() 

}

    fn absorb(state: &mut Self::StateCPU, inputs: &[F]) { unreachable!() 

}

    fn squeeze(state: &mut Self::StateCPU) -> F { unreachable!() 

}
}

// Inherit HashCPU trait from PoseidonChip.
impl<F: PoseidonField> HashCPU<F, F> for VarLenPoseidonGadget<F> {
    fn hash(inputs: &[F]) -> F { unreachable!() 

}
}

// Implement auxiliary functions for variable length hashing.
impl<F: PoseidonField> VarLenPoseidonGadget<F> {
    /// Updates the internal state `register` with the `chunk` if `update` is
    /// true. Otherwise, `register` is left unchanged.
    /// `chunk` is expected to have length `RATE`.
    fn cond_update(
        &self,
        layouter: &mut impl Layouter<F>,
        register: &AssignedRegister<F>,
        chunk: &[AssignedNative<F>],
        update: &AssignedBit<F>,
    ) -> Result<AssignedRegister<F>, Error> { unreachable!() 















}

    /// Format the last chunk of data so it is padded and zeroed.
    /// Given chunk = [x1, x2, ..., xn], with n = RATE, returns [x1, ...,
    /// x_{offset-1}, len, 0, ..., 0]. If offset = 0, the chunk is returned
    /// intact.
    ///
    /// If `RATE = 2`, no zeros are added after `len`.
    fn pad_last_chunk(
        &self,
        layouter: &mut impl Layouter<F>,
        chunk: &[AssignedNative<F>],
        len: &AssignedNative<F>,
        offset: &AssignedNative<F>,
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 






















}
}

impl<F: PoseidonField, const MAX_LEN: usize>
    VarHashInstructions<F, MAX_LEN, AssignedNative<F>, AssignedNative<F>, RATE>
    for VarLenPoseidonGadget<F>
{
    /// Hashes the variable-length vector inputs.
    ///
    /// # Panics
    ///
    /// If `MAX_LEN` is not a multiple of `RATE`.
    fn varhash(
        &self,
        layouter: &mut impl Layouter<F>,
        input: &AssignedVector<F, AssignedNative<F>, MAX_LEN, RATE>,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 



























































}
}

#[cfg(test)]
mod tests {
    use ff::Field;
    use midnight_proofs::{
        circuit::{SimpleFloorPlanner, Value},
        dev::MockProver,
        plonk::{Circuit, ConstraintSystem},
    };
    use rand::SeedableRng;
    use rand_chacha::ChaCha12Rng;

    use super::*;
    use crate::{
        field::{
            decomposition::chip::{P2RDecompositionChip, P2RDecompositionConfig},
            NativeChip, NativeGadget,
        },
        hash::poseidon::PoseidonChip,
        instructions::{hash::VarHashInstructions, AssertionInstructions, SpongeCPU},
        utils::{circuit_modeling::circuit_to_json, util::FromScratch},
        vec::vector_gadget::VectorGadget,
    };

    // Native gadget functions.
    type NG<F> = NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>>;

    /// Variable-length hash circuit.
    #[derive(Clone, Debug, Default)]
    struct VarCircuit<F, const MAX_LEN: usize> {
        inputs: Value<Vec<F>>,
        expected: F,
    }

    impl<F: PoseidonField, const MAX_LEN: usize> Circuit<F> for VarCircuit<F, MAX_LEN> {
        type Config = (
            P2RDecompositionConfig,
            <PoseidonChip<F> as FromScratch<F>>::Config,
        );
        type FloorPlanner = SimpleFloorPlanner;
        type Params = ();

        fn without_witnesses(&self) -> Self {
            unreachable!()
        }

        fn configure(meta: &mut ConstraintSystem<F>) -> Self::Config {
            let committed_instance_column = meta.instance_column();
            let instance_column = meta.instance_column();
            let native_config = NG::<F>::configure_from_scratch(
                meta,
                &[committed_instance_column, instance_column],
            );
            let poseidon_config = PoseidonChip::configure_from_scratch(
                meta,
                &[committed_instance_column, instance_column],
            );
            (native_config, poseidon_config)
        }

        fn synthesize(
            &self,
            config: Self::Config,
            mut layouter: impl Layouter<F>,
        ) -> Result<(), Error> {
            let native_gadget = NG::<F>::new_from_scratch(&config.0);
            let poseidon_chip = PoseidonChip::new_from_scratch(&config.1);

            let vec_gadget = VectorGadget::new(&native_gadget);
            let varlen_poseidon_gadget = VarLenPoseidonGadget::new(&poseidon_chip, &native_gadget);

            let assigned_input: AssignedVector<F, AssignedNative<F>, MAX_LEN, RATE> =
                vec_gadget.assign(&mut layouter, self.inputs.clone())?;

            let output = varlen_poseidon_gadget.varhash(&mut layouter, &assigned_input)?;
            native_gadget.assert_equal_to_fixed(&mut layouter, &output, self.expected)?;

            native_gadget.load_from_scratch(&mut layouter)?;
            poseidon_chip.load_from_scratch(&mut layouter)
        }
    }

    fn run_varhash_test<F, const MAX_LEN: usize>(inputs: &[F], cost_model: bool)
    where
        F: PoseidonField + ff::FromUniformBytes<64> + Ord,
    {
        let mut cpu_state = <PoseidonChip<F> as SpongeCPU<_, _>>::init(None);
        <PoseidonChip<F> as SpongeCPU<_, _>>::absorb(&mut cpu_state, inputs);
        let expected = <PoseidonChip<F> as SpongeCPU<_, _>>::squeeze(&mut cpu_state);

        let circuit = VarCircuit::<F, MAX_LEN> {
            inputs: Value::known(inputs.to_vec()),
            expected,
        };

        let k = 14;

        MockProver::run(k, &circuit, vec![vec![], vec![]]).unwrap().assert_satisfied();

        if cost_model {
            circuit_to_json(
                "Poseidon",
                format!("VarHash with max length {MAX_LEN}").as_str(),
                circuit,
            );
        }
    }

    #[test]
    fn test_poseidon_varhash() {
        type F = midnight_curves::Fq;

        // Create a random number generator
        let mut rng = ChaCha12Rng::seed_from_u64(0xdeadcafe);
        let inputs = (0..500).map(|_| F::random(&mut rng)).collect::<Vec<_>>();

        run_varhash_test::<_, 256>(&inputs[..0], false);
        run_varhash_test::<_, 256>(&inputs[..100], false);
        run_varhash_test::<_, 256>(&inputs[..255], false);
        run_varhash_test::<_, 256>(&inputs[..256], false);
        run_varhash_test::<_, 512>(&inputs[..400], false);
    }
}
