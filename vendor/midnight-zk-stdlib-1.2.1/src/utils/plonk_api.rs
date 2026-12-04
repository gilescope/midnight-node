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

//! Interface used for running real tests.

#[cfg(test)]
use std::time::Instant;
use std::



marker::PhantomData

;

use midnight_curves::Bls12;
use midnight_proofs::{
    plonk::{
        create_proof, keygen_pk, keygen_vk, prepare, Circuit, Error, ProvingKey, VerifyingKey,
    },
    poly::{
        commitment::Guard,
        kzg::{
            params::{ParamsKZG, ParamsVerifierKZG},
            KZGCommitmentScheme,
        },
    },
    transcript::{CircuitTranscript, Hashable, Sampleable, Transcript, TranscriptHash}
,
};
use rand::{CryptoRng, RngCore};
use sha2::Digest;

use crate::{MidnightVK, Relation};

macro_rules! plonk_api {
    ($name:ident, $engine:ty, $native:ty, $curve:ty, $projective:ty) => {
        /// A struct providing all the basic functions of the PLONK proving system.
        #[derive(Debug)]
        pub struct $name<Relation> {
            _marker: PhantomData<Relation>,
        }

        impl<Relation> $name<Relation>
        where
            Relation: Circuit<$native> + Clone,
        {
            /// PLONK VK setup for the given circuit. Downsizes the parameters to match
            /// the size of the circuit.
            pub fn setup_vk(
                params: &ParamsKZG<$engine>,
                circuit: &Relation,
            ) -> VerifyingKey<$native, KZGCommitmentScheme<$engine>> {
                #[cfg(test)]
                let start = Instant::now();
                let vk = keygen_vk(params, circuit).expect("keygen_vk should not fail");
                #[cfg(test)]
                println!("Generated vk in {} ms", start.elapsed().as_millis());

                vk
            }

            /// PLONK PK setup for the given circuit.
            pub fn setup_pk(
                circuit: &Relation,
                vk: &VerifyingKey<$native, KZGCommitmentScheme<$engine>>,
            ) -> ProvingKey<$native, KZGCommitmentScheme<$engine>> {
                #[cfg(test)]
                let start = Instant::now();
                let pk = keygen_pk(vk.clone(), circuit).expect("keygen_pk should not fail");
                #[cfg(test)]
                println!("Generated pk in {} ms", start.elapsed().as_millis());

                pk
            }

            /// PLONK proving algorithm.
            pub fn prove<H>(
                params: &ParamsKZG<$engine>,
                pk: &ProvingKey<$native, KZGCommitmentScheme<$engine>>,
                circuit: &Relation,
                nb_instance_commitments: usize,
                pi: &[&[$native]],
                rng: impl RngCore + CryptoRng,
            ) -> Result<Vec<u8>, Error>
            where
                H: TranscriptHash,
                $projective: Hashable<H>,
                $native: Hashable<H> + Sampleable<H>,
            {
                #[cfg(test)]
                let start = Instant::now();
                let proof = {
                    let mut transcript = CircuitTranscript::init();
                    create_proof::<
                        $native,
                        KZGCommitmentScheme<$engine>,
                        CircuitTranscript<H>,
                        Relation,
                    >(
                        params,
                        pk,
                        &[circuit.clone()],
                        nb_instance_commitments,
                        &[pi],
                        rng,
                        &mut transcript,
                    )?;
                    transcript.finalize()
                };

                #[cfg(test)]
                {
                    println!("Generated proof in {:?} ms", start.elapsed().as_millis());
                    println!("Proof size: {:?} bytes.", proof.len())
                };

                Ok(proof)
            }

            /// PLONK verification algorithm.
            pub fn verify<H>(
                params_verifier: &ParamsVerifierKZG<$engine>,
                vk: &VerifyingKey<$native, KZGCommitmentScheme<$engine>>,
                instance_commitments: &[$curve],
                pi: &[&[$native]],
                proof: &[u8],
            ) -> Result<(), Error>
            where
                H: TranscriptHash,
                $projective: Hashable<H>,
                $native: Hashable<H> + Sampleable<H>,
            {
                let mut transcript = CircuitTranscript::init_from_bytes(proof);

                #[cfg(test)]
                let start = Instant::now();
                let res = prepare::<$native, KZGCommitmentScheme<$engine>, CircuitTranscript<H>>(
                    vk,
                    &[&instance_commitments.iter().map(|c| c.into()).collect::<Vec<_>>()],
                    &[pi],
                    &mut transcript,
                )?;
                transcript.assert_empty().map_err(|_| Error::Opening)?;
                let res = res.verify(params_verifier);
                #[cfg(test)]
                println!("Proof verified in {:?} us", start.elapsed().as_micros());
                res.map_err(|_| Error::Opening)
            }
        }
    };
}

plonk_api!(
    BlstPLONK,
    midnight_curves::Bls12,
    midnight_curves::Fq,
    midnight_curves::G1Affine,
    midnight_curves::G1Projective
);



