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

//! Transcript gadget module, for in-circuit Fiat-Shamir.
//! Shall we adopt the [SAFE API](https://hackmd.io/bHgsH6mMStCVibM_wYvb2w)?

use ff::Field;
use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::Error,
    transcript::{CircuitTranscript, Transcript},
};

use crate::{
    instructions::{AssignmentInstructions, PublicInputInstructions, SpongeInstructions},
    types::AssignedNative,
    verifier::SelfEmulation,
};

type SpongeState<S> = <<S as SelfEmulation>::SpongeChip as SpongeInstructions<
    <S as SelfEmulation>::F,
    AssignedNative<<S as SelfEmulation>::F>,
    AssignedNative<<S as SelfEmulation>::F>,
>>::State;

/// Gadget used to run the transcript reader in-circuit.
#[derive(Clone, Debug)]
pub struct TranscriptGadget<S: SelfEmulation> {
    scalar_chip: S::ScalarChip,
    curve_chip: S::CurveChip,
    sponge_chip: S::SpongeChip,
    sponge_state: Option<SpongeState<S>>,
    // Track the number of field elements we have in the buffer.
    input_len: usize,
    // Transcript reader is included, to help parse the proof. This parsing
    // *does not* need to be verified in-circuit.
    transcript_reader: Option<CircuitTranscript<S::Hash>>,
}

impl<S: SelfEmulation> TranscriptGadget<S> {
    /// Creates a new `TranscriptGadget` from the corresponding chips.
    pub fn new(
        scalar_chip: &S::ScalarChip,
        curve_chip: &S::CurveChip,
        sponge_chip: &S::SpongeChip,
    ) -> Self { unreachable!() 








}

    /// Initialises the `TranscriptGadget`, by initialising the sponge buffer,
    /// from a given witnessed proof in the form of `Value<Vec<u8>>`.
    pub fn init_with_proof(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
        proof: Value<Vec<u8>>,
    ) -> Result<(), Error> { unreachable!() 













}

    /// Absorbs a scalar into the transcript.
    pub fn common_scalar(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
        scalar: &AssignedNative<S::F>,
    ) -> Result<(), Error> { unreachable!() 



}

    /// Absorbs a point into the transcript.
    pub fn common_point(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
        point: &S::AssignedPoint,
    ) -> Result<(), Error> { unreachable!() 






}

    /// Derives a scalar challenge from the current transcript.
    pub fn squeeze_challenge(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
    ) -> Result<AssignedNative<S::F>, Error> { unreachable!() 


}

    /// Reads a point from the reader buffer, and adds it to the transcript.
    /// Think of the read point as a witness freely chosen by the prover.
    ///
    /// # Warning
    ///
    /// The received points are not enforced to be part of the relevant prime
    /// order subgroup.
    pub fn read_point(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
    ) -> Result<S::AssignedPoint, Error> { unreachable!() 












}

    /// Reads a scalar from the reader buffer, and adds it to the transcript.
    /// Think of the read scalar as a witness freely chosen by the prover.
    pub fn read_scalar(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
    ) -> Result<AssignedNative<S::F>, Error> { unreachable!() 












}
}

#[cfg(any(test, feature = "testing"))]
use midnight_proofs::plonk::{Advice, Column, ConstraintSystem, Fixed, Instance};

#[cfg(any(test, feature = "testing"))]
use crate::testing_utils::FromScratch;

#[cfg(any(test, feature = "testing"))]
impl<S: SelfEmulation> FromScratch<S::F> for TranscriptGadget<S>
where
    S::ScalarChip: FromScratch<S::F>,
    S::CurveChip: FromScratch<S::F>,
    S::SpongeChip: FromScratch<S::F>,
{
    type Config = (
        <S::ScalarChip as FromScratch<S::F>>::Config,
        <S::CurveChip as FromScratch<S::F>>::Config,
        <S::SpongeChip as FromScratch<S::F>>::Config,
    );

    fn new_from_scratch(config: &Self::Config) -> Self {
        let scalar_chip = S::ScalarChip::new_from_scratch(&config.0);
        let curve_chip = S::CurveChip::new_from_scratch(&config.1);
        let sponge_chip = S::SpongeChip::new_from_scratch(&config.2);
        TranscriptGadget::new(&scalar_chip, &curve_chip, &sponge_chip)
    }

    fn load_from_scratch(&self, layouter: &mut impl Layouter<S::F>) -> Result<(), Error> {
        self.scalar_chip.load_from_scratch(layouter)?;
        self.curve_chip.load_from_scratch(layouter)?;
        self.sponge_chip.load_from_scratch(layouter)
    }

    fn configure_from_scratch(
        meta: &mut ConstraintSystem<S::F>,
        advice_columns: &mut Vec<Column<Advice>>,
        fixed_columns: &mut Vec<Column<Fixed>>,
        instance_columns: &[Column<Instance>; 2],
    ) -> Self::Config {
        (
            S::ScalarChip::configure_from_scratch(
                meta,
                advice_columns,
                fixed_columns,
                instance_columns,
            ),
            S::CurveChip::configure_from_scratch(
                meta,
                advice_columns,
                fixed_columns,
                instance_columns,
            ),
            S::SpongeChip::configure_from_scratch(
                meta,
                advice_columns,
                fixed_columns,
                instance_columns,
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use ff::Field;
    use group::Group;
    use midnight_proofs::{
        circuit::{Layouter, SimpleFloorPlanner, Value},
        dev::MockProver,
        plonk::{Circuit, ConstraintSystem, Error},
        transcript::{CircuitTranscript, Transcript},
    };
    use rand::rngs::OsRng;

    use super::*;
    use crate::{instructions::PublicInputInstructions, verifier::types::BlstrsEmulation};

    const SIZE: usize = 12;

    type S = BlstrsEmulation;

    type F = <S as SelfEmulation>::F;
    type C = <S as SelfEmulation>::C;

    #[derive(Clone, Debug, Default)]
    struct TestCircuit {
        points: Value<[C; SIZE]>,
        scalars: Value<[F; SIZE]>,
    }

    fn configure(
        meta: &mut ConstraintSystem<F>,
    ) -> <TranscriptGadget<S> as FromScratch<F>>::Config {
        let committed_instance_column = meta.instance_column();
        let instance_column = meta.instance_column();
        TranscriptGadget::<S>::configure_from_scratch(
            meta,
            &mut vec![],
            &mut vec![],
            &[committed_instance_column, instance_column],
        )
    }

    impl Circuit<F> for TestCircuit {
        type Config = <TranscriptGadget<S> as FromScratch<F>>::Config;
        type FloorPlanner = SimpleFloorPlanner;
        type Params = ();

        fn without_witnesses(&self) -> Self {
            TestCircuit::default()
        }

        fn configure(meta: &mut ConstraintSystem<F>) -> Self::Config {
            configure(meta)
        }

        fn synthesize(
            &self,
            config: Self::Config,
            mut layouter: impl Layouter<F>,
        ) -> Result<(), Error> {
            let mut transcript_gadget = TranscriptGadget::<S>::new_from_scratch(&config);
            transcript_gadget.init_with_proof(&mut layouter, Value::unknown())?;

            let assigned_scalars = transcript_gadget
                .scalar_chip
                .assign_many(&mut layouter, &self.scalars.transpose_array())?;

            let assigned_points = self
                .points
                .transpose_array()
                .iter()
                .map(|p| {
                    S::assign_without_subgroup_check(
                        &mut layouter,
                        &transcript_gadget.curve_chip,
                        *p,
                    )
                })
                .collect::<Result<Vec<_>, Error>>()?;

            for i in 0..(SIZE / 2) {
                transcript_gadget.common_scalar(&mut layouter, &assigned_scalars[i])?;
                transcript_gadget.common_point(&mut layouter, &assigned_points[i])?;
            }

            let challenge_1 = transcript_gadget.squeeze_challenge(&mut layouter)?;
            transcript_gadget
                .scalar_chip
                .constrain_as_public_input(&mut layouter, &challenge_1)?;

            for i in (SIZE / 2)..SIZE {
                transcript_gadget.common_scalar(&mut layouter, &assigned_scalars[i])?;
                transcript_gadget.common_point(&mut layouter, &assigned_points[i])?;
            }

            let challenge_2 = transcript_gadget.squeeze_challenge(&mut layouter)?;
            transcript_gadget
                .scalar_chip
                .constrain_as_public_input(&mut layouter, &challenge_2)?;

            transcript_gadget.load_from_scratch(&mut layouter)
        }
    }

    #[test]
    fn test_transcript_gadget() {
        let scalars: [F; SIZE] = core::array::from_fn(|_| F::random(OsRng));
        let points: [C; SIZE] = core::array::from_fn(|_| C::random(OsRng));

        let circuit = TestCircuit {
            points: Value::known(points),
            scalars: Value::known(scalars),
        };

        let mut off_circuit_transcript = CircuitTranscript::<<S as SelfEmulation>::Hash>::init();

        for i in 0..(SIZE / 2) {
            off_circuit_transcript.common(&scalars[i]).unwrap();
            off_circuit_transcript.common::<C>(&points[i]).unwrap();
        }

        let challenge_1: F = off_circuit_transcript.squeeze_challenge();

        for i in (SIZE / 2)..SIZE {
            off_circuit_transcript.common(&scalars[i]).unwrap();
            off_circuit_transcript.common::<C>(&points[i]).unwrap();
        }

        let challenge_2 = off_circuit_transcript.squeeze_challenge();

        let public_inputs = vec![vec![], vec![challenge_1, challenge_2]];
        let prover = MockProver::run(&circuit, public_inputs).unwrap();
        prover.assert_satisfied();
    }
}
