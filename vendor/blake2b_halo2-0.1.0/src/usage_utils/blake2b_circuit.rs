//! This is an example circuit of how you should use the Blake2b chip

use crate::blake2b::blake2b_chip::{Blake2bChip, Blake2bConfig};
use crate::types::AssignedNative;
use ff::PrimeField;
use midnight_proofs::circuit::{Layouter, SimpleFloorPlanner, Value};
use midnight_proofs::plonk::{Advice, Circuit, Column, ConstraintSystem, Error, Instance};
use std::array;

/// The struct of the circuit. It contains the input and key that will be hashed. Also
/// the sizes of the input, key and output.
#[derive(Clone, Debug)]
pub struct Blake2bCircuit<F: PrimeField> {
    /// The input and the key should be unknown for the verifier.
    input: Vec<Value<F>>,
    key: Vec<Value<F>>,
    /// All the sizes should be known at circuit building time, so we don't store them as values.
    input_size: usize,
    key_size: usize,
    output_size: usize,
}

impl<F: PrimeField> Circuit<F> for Blake2bCircuit<F> {
    type Config = (Blake2bConfig, Column<Instance>);
    type Params = ();
    type FloorPlanner = SimpleFloorPlanner;

    fn without_witnesses(&self) -> Self { unreachable!() 










}

    fn configure(meta: &mut ConstraintSystem<F>) -> Self::Config { unreachable!() 






}

    fn synthesize(
        &self,
        config: Self::Config,
        mut layouter: impl Layouter<F>,
    ) -> Result<(), Error> { unreachable!() 



















}
}

impl<F: PrimeField> Blake2bCircuit<F> {
    /// This method creates a new instance of the circuit with the given input, key and output sizes.
    pub fn new(
        input: Vec<Value<F>>,
        input_size: usize,
        key: Vec<Value<F>>,
        key_size: usize,
        output_size: usize,
    ) -> Self { unreachable!() 







}

    /// Here the inputs are stored in the trace. It doesn't really matter how they're stored, this
    /// specific circuit uses the limb columns to do it but that's arbitrary.
    fn assign_inputs_to_the_trace(
        config: Blake2bConfig,
        layouter: &mut impl Layouter<F>,
        input: &[Value<F>],
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 























}
}
