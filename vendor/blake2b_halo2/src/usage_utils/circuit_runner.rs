//! Circuit runner module for creating Blake2bCircuit, synthesizing, proving and verifying it.
//! It can work with both Mock Prover and Real Prover.

use midnight_proofs::dev::MockProver;
use midnight_curves::bls12_381::{Bls12, Fq};
use midnight_proofs::{
    plonk::{create_proof, keygen_pk, keygen_vk_with_k, prepare, ProvingKey, VerifyingKey},
    poly::{
        commitment::Guard,
        kzg::{params::ParamsKZG, KZGCommitmentScheme},
    },
    transcript::{CircuitTranscript, Transcript},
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
    /// Preprocess inputs, synthesize, prove and verify the circuit using Mock Prover
    pub fn mocked_preprocess_inputs_synthesize_prove_and_verify(
        input: &String,
        key: &String,
        expected: &String,
    ) { unreachable!() 





}

    /// Verify the circuit using Mock Prover
    pub fn verify_mock_prover(prover: MockProver<Fq>) { unreachable!() 

}

    /// Create and run the Mock Prover using public inputs
    pub fn mock_prove_with_public_inputs_ref(
        expected_output_fields: &[Fq],
        circuit: &Blake2bCircuit<Fq>,
    ) -> MockProver<Fq> { unreachable!() 

}

    /// Create circuit for the given inputs
    pub fn create_circuit_for_inputs(
        input_values: Vec<Value<Fq>>,
        input_size: usize,
        key_values: Vec<Value<Fq>>,
        key_size: usize,
        output_size: usize,
    ) -> Blake2bCircuit<Fq> { unreachable!() 

}

    /// Create circuit for the given inputs. In this function the inputs are packed in a
    /// Blake2bCircuitInputs struct to avoid passing multiple parameters to the function
    pub fn create_circuit_for_packed_inputs(ci: Blake2bCircuitInputs) -> Blake2bCircuit<Fq> { unreachable!() 

}

    /// Convert the input, key and expected output in byte blocks
    /// For the input and key, blocks are made of values, since they are private inputs of the
    /// circuit
    pub fn prepare_parameters_for_test(
        input: &String,
        key: &String,
        expected: &String,
    ) -> Blake2bCircuitInputs { unreachable!() 






















}

    /// Convert the expected output of the circuit in byte blocks
    pub fn formed_output_block_for(output: &String) -> ([u8; 64], usize) { unreachable!() 



}
}

/// Circuit runner methods for Real Prover
impl CircuitRunner {
    /// Preprocess inputs, synthesize, prove and verify the circuit using a real prover
    pub fn real_preprocess_inputs_synthesize_prove_and_verify(
        input: String,
        out: String,
        key: String,
    ) -> Result<(), Error> { unreachable!() 










}

    /// Create the verifying key for the given circuit and parameters
    pub fn create_vk(
        circuit: &Blake2bCircuit<Fq>,
        params: &ParamsKZG<Bls12>,
    ) -> VerifyingKey<Fq, KZGCommitmentScheme<Bls12>> { unreachable!() 

}

    /// Create the proving key for the given circuit and parameters
    pub fn create_pk(
        circuit: &Blake2bCircuit<Fq>,
        vk: VerifyingKey<Fq, KZGCommitmentScheme<Bls12>>,
    ) -> ProvingKey<Fq, KZGCommitmentScheme<Bls12>> { unreachable!() 

}

    /// Create the proof for the given circuit and parameters
    pub fn create_proof(
        expected_output_fields: &[Fq],
        circuit: Blake2bCircuit<Fq>,
        params: &ParamsKZG<Bls12>,
        pk: &ProvingKey<Fq, KZGCommitmentScheme<Bls12>>,
    ) -> Vec<u8> { unreachable!() 












}

    /// Verify the proof for the given circuit and parameters
    pub fn verify(
        expected_output_fields: &[Fq],
        params: &ParamsKZG<Bls12>,
        pk: ProvingKey<Fq, KZGCommitmentScheme<Bls12>>,
        proof: &[u8],
    ) -> Result<(), Error> { unreachable!() 












}
}
