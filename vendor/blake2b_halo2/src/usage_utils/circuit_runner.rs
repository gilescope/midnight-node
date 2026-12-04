//! Circuit runner module for creating Blake2bCircuit, synthesizing, proving and verifying it.
//! It can work with both Mock Prover and Real Prover.

use midnight_proofs::dev::MockProver;
use midnight_curves::bls12_381::{Bls12, Fq};
use midnight_proofs::{
    plonk::{ProvingKey, VerifyingKey},
    poly::

kzg::{params::ParamsKZG, KZGCommitmentScheme}

,
};
use blake2b_simd::State as Blake2bState;
use midnight_proofs::circuit::Value;
use midnight_proofs::plonk::Error;
use crate::usage_utils::blake2b_circuit::Blake2bCircuit;

/// The inputs for the Blake2bCircuit. This helps us to avoid passing multiple parameters to the
/// methods that create circuits
pub type Blake2bCircuitInputs = (Vec<Value<Fq>>, usize, Vec<Value<Fq>>, usize, [Fq; 64], usize);

/// Circuit runner struct
#[derive(Debug)]
pub struct CircuitRunner;

/// Circuit runner methods for Mock Prover
impl CircuitRunner {






}

/// Circuit runner methods for Real Prover
impl CircuitRunner {



    /// Create the proof for the given circuit and parameters
    pub fn create_proof(
        expected_output_fields: &[Fq],
        circuit: Blake2bCircuit<Fq>,
        params: &ParamsKZG<Bls12>,
        pk: &ProvingKey<Fq, KZGCommitmentScheme<Bls12>>,
    ) -> Vec<u8> { unreachable!() 












}

}
