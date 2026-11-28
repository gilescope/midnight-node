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

use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::Error,
};
use num_bigint::BigUint;

use crate::{
    field::{
        decomposition::chip::P2RDecompositionChip, AssignedBounded, AssignedNative, NativeChip,
        NativeGadget,
    },
    instructions::{
        division::DivisionInstructions,
        vector::{VectorBounds, VectorInstructions},
        ArithInstructions, AssertionInstructions, AssignmentInstructions, BinaryInstructions,
        ComparisonInstructions, ControlFlowInstructions, EqualityInstructions,
        RangeCheckInstructions,
    },
    types::{AssignedBit, AssignedVector, InnerValue, Vectorizable},
    vec::get_lims,
    CircuitField,
};

type NG<F> = NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>>;

#[derive(Clone, Debug)]
/// A gadget for vector operations of elements that are or fit within a native
/// field element:
pub struct VectorGadget<F: CircuitField> {
    native_gadget: NG<F>,
}

impl<F> VectorGadget<F>
where
    F: CircuitField,
{
    /// Create a new vector gadgets.
    pub fn new(native_gadget: &NG<F>) -> Self {
        Self {
            native_gadget: native_gadget.clone(),
        }
    }
}

impl<F, T, const M: usize, const A: usize> VectorInstructions<F, T, M, A> for VectorGadget<F>
where
    F: CircuitField,
    T: Vectorizable,
    T::Element: Copy,
    NG<F>: RangeCheckInstructions<F, AssignedNative<F>>
        + AssignmentInstructions<F, T>
        + AssignmentInstructions<F, AssignedNative<F>>
        + AssignmentInstructions<F, AssignedBit<F>>
        + EqualityInstructions<F, AssignedNative<F>>
        + BinaryInstructions<F>
        + ControlFlowInstructions<F, AssignedNative<F>>
        + ControlFlowInstructions<F, T>
        + DivisionInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedBit<F>>
        + ArithInstructions<F, AssignedNative<F>>,
{
    fn resize<const L: usize>(
        &self,
        layouter: &mut impl Layouter<F>,
        input: AssignedVector<F, T, M, A>,
    ) -> Result<AssignedVector<F, T, L, A>, Error> { unreachable!() 














}

    fn assign_with_filler(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<Vec<T::Element>>,
        filler: Option<T::Element>,
    ) -> Result<AssignedVector<F, T, M, A>, Error> { unreachable!() 



























}

    fn padding_flag(
        &self,
        layouter: &mut impl Layouter<F>,
        input: &AssignedVector<F, T, M, A>,
    ) -> Result<(Box<[AssignedBit<F>; M]>, VectorBounds<F>), Error> { unreachable!() 
























}

    fn get_limits(
        &self,
        layouter: &mut impl Layouter<F>,
        input: &AssignedVector<F, T, M, A>,
    ) -> Result<(AssignedNative<F>, AssignedNative<F>), Error> { unreachable!() 


















}

    fn trim_beginning(
        &self,
        layouter: &mut impl Layouter<F>,
        input: &AssignedVector<F, T, M, A>,
        n_elems: usize,
    ) -> Result<AssignedVector<F, T, M, A>, Error> { unreachable!() 




























































}
}

impl<F, const M: usize, T, const A: usize> AssignmentInstructions<F, AssignedVector<F, T, M, A>>
    for VectorGadget<F>
where
    F: CircuitField,
    T: Vectorizable,
    T::Element: Copy,
    Self: VectorInstructions<F, T, M, A>,
{
    fn assign_fixed(
        &self,
        _layouter: &mut impl Layouter<F>,
        _constant: <AssignedVector<F, T, M, A> as InnerValue>::Element,
    ) -> Result<AssignedVector<F, T, M, A>, Error> { unreachable!() 

}

    fn assign(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<<AssignedVector<F, T, M, A> as InnerValue>::Element>,
    ) -> Result<AssignedVector<F, T, M, A>, Error> { unreachable!() 

}
}

impl<F, const M: usize, T, const A: usize> EqualityInstructions<F, AssignedVector<F, T, M, A>>
    for VectorGadget<F>
where
    F: CircuitField,
    T: Vectorizable,
    T::Element: Copy,
    Self: VectorInstructions<F, T, M, A>,
    NG<F>: ArithInstructions<F, AssignedNative<F>>
        + EqualityInstructions<F, T>
        + EqualityInstructions<F, AssignedNative<F>>
        + BinaryInstructions<F>,
{
    fn is_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedVector<F, T, M, A>,
        y: &AssignedVector<F, T, M, A>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 

















}

    fn is_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedVector<F, T, M, A>,
        y: &AssignedVector<F, T, M, A>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 


}

    fn is_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedVector<F, T, M, A>,
        constant: Vec<T::Element>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 













}

    fn is_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedVector<F, T, M, A>,
        constant: Vec<T::Element>,
    ) -> Result<AssignedBit<F>, Error> { unreachable!() 


}
}

impl<F, T, const M: usize, const A: usize> AssertionInstructions<F, AssignedVector<F, T, M, A>>
    for VectorGadget<F>
where
    F: CircuitField,
    T: Vectorizable,
    T::Element: Copy,
    Self: VectorInstructions<F, T, M, A> + EqualityInstructions<F, AssignedVector<F, T, M, A>>,
    NG<F>: ArithInstructions<F, AssignedNative<F>>
        + EqualityInstructions<F, T>
        + EqualityInstructions<F, AssignedNative<F>>
        + AssertionInstructions<F, AssignedBit<F>>
        + AssertionInstructions<F, T>
        + BinaryInstructions<F>,
{
    fn assert_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedVector<F, T, M, A>,
        y: &AssignedVector<F, T, M, A>,
    ) -> Result<(), Error> { unreachable!() 


}

    fn assert_not_equal(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedVector<F, T, M, A>,
        y: &AssignedVector<F, T, M, A>,
    ) -> Result<(), Error> { unreachable!() 


}

    fn assert_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedVector<F, T, M, A>,
        constant: <AssignedVector<F, T, M, A> as InnerValue>::Element,
    ) -> Result<(), Error> { unreachable!() 










}

    fn assert_not_equal_to_fixed(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedVector<F, T, M, A>,
        constant: <AssignedVector<F, T, M, A> as InnerValue>::Element,
    ) -> Result<(), Error> { unreachable!() 


}
}

#[cfg(any(test, feature = "testing"))]
use midnight_proofs::plonk::{Advice, Column, ConstraintSystem, Fixed, Instance};

#[cfg(any(test, feature = "testing"))]
use crate::testing_utils::FromScratch;

#[cfg(any(test, feature = "testing"))]
impl<F: CircuitField> FromScratch<F> for VectorGadget<F> {
    type Config = <NG<F> as FromScratch<F>>::Config;

    fn new_from_scratch(config: &Self::Config) -> Self {
        Self {
            native_gadget: <NG<F> as FromScratch<F>>::new_from_scratch(config),
        }
    }

    fn configure_from_scratch(
        meta: &mut ConstraintSystem<F>,
        advice_columns: &mut Vec<Column<Advice>>,
        fixed_columns: &mut Vec<Column<Fixed>>,
        instance_columns: &[Column<Instance>; 2],
    ) -> Self::Config {
        <NG<F>>::configure_from_scratch(meta, advice_columns, fixed_columns, instance_columns)
    }

    fn load_from_scratch(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        self.native_gadget.load_from_scratch(layouter)
    }
}

#[cfg(test)]
mod tests {
    use ff::{Field, FromUniformBytes};
    use midnight_proofs::{
        circuit::{Layouter, SimpleFloorPlanner, Value},
        dev::MockProver,
        plonk::{Circuit, ConstraintSystem},
    };
    use rand_chacha::{rand_core::SeedableRng, ChaCha12Rng};

    use super::*;
    use crate::{
        field::{
            decomposition::chip::{P2RDecompositionChip, P2RDecompositionConfig},
            AssignedNative, NativeChip, NativeGadget,
        },
        testing_utils::FromScratch,
        utils::circuit_modeling::{circuit_to_json, cost_measure_end, cost_measure_start},
    };

    struct TestCircuit<F: CircuitField, const M: usize, const A: usize> {
        input_1: Value<Vec<F>>,
        input_2: Vec<F>, // We don't use value here in order to easily mutate the padding.
        opts: TestOpts,
    }

    enum TestOpts {
        // Tests vector equality.
        Eq { mutate_padding: bool, equal: bool },
        // Test data limit (indices) on a vector.
        Limits,
        // Test padding_flag instruction.
        Padding,
        // Test trim.
        Trim { trim_size: usize },
    }

    type NG<F> = NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>>;

    impl<F: CircuitField, const M: usize, const A: usize> Circuit<F> for TestCircuit<F, M, A> {
        type Config = P2RDecompositionConfig;

        type FloorPlanner = SimpleFloorPlanner;

        type Params = ();

        fn without_witnesses(&self) -> Self {
            unreachable!();
        }

        fn configure(meta: &mut ConstraintSystem<F>) -> Self::Config {
            let comm_ic = meta.instance_column();
            let instance_column = meta.instance_column();
            NativeGadget::configure_from_scratch(
                meta,
                &mut vec![],
                &mut vec![],
                &[comm_ic, instance_column],
            )
        }

        fn synthesize(
            &self,
            config: Self::Config,
            mut layouter: impl Layouter<F>,
        ) -> Result<(), Error> {
            let ng = NG::<F>::new_from_scratch(&config);
            let vg = VectorGadget::new(&ng);

            cost_measure_start(&mut layouter);
            match self.opts {
                TestOpts::Eq {
                    mutate_padding,
                    equal,
                } => {
                    let vec_1: AssignedVector<F, AssignedNative<F>, M, A> =
                        vg.assign(&mut layouter, self.input_1.clone())?;

                    let mut vec_2: AssignedVector<F, AssignedNative<F>, M, A> =
                        vg.assign(&mut layouter, Value::known(self.input_2.clone()))?;

                    // Mutate padding
                    if mutate_padding {
                        let range = get_lims::<M, A>(self.input_2.len());
                        for i in 0..range.start {
                            vec_2.buffer[i] =
                                ng.add_constant(&mut layouter, &vec_2.buffer[i], F::ONE)?;
                        }
                        for i in range.end..M {
                            vec_2.buffer[i] =
                                ng.add_constant(&mut layouter, &vec_2.buffer[i], F::ONE)?;
                        }
                    }

                    let check = vg.is_equal(&mut layouter, &vec_1, &vec_2)?;

                    ng.assert_equal_to_fixed(&mut layouter, &check, equal)?;
                }
                TestOpts::Limits => {
                    let vec_1: AssignedVector<F, AssignedNative<F>, M, A> =
                        vg.assign(&mut layouter, self.input_1.clone())?;

                    let limits = vg.get_limits(&mut layouter, &vec_1)?;
                    let (start, end) = vec_1
                        .len
                        .value()
                        .map(|l| {
                            let len: usize = l.to_biguint().try_into().unwrap();
                            let range = get_lims::<M, A>(len);
                            (F::from(range.start as u64), F::from(range.end as u64))
                        })
                        .unzip();
                    let start = ng.assign(&mut layouter, start)?;
                    let end = ng.assign(&mut layouter, end)?;
                    ng.assert_equal(&mut layouter, &limits.0, &start)?;
                    ng.assert_equal(&mut layouter, &limits.1, &end)?;
                }

                TestOpts::Padding => {
                    let vec_1: AssignedVector<F, AssignedNative<F>, M, A> =
                        vg.assign(&mut layouter, self.input_1.clone())?;

                    let expected: [Value<bool>; M] = vec_1
                        .len
                        .value()
                        .map(|l| {
                            let len: usize = l.to_biguint().try_into().unwrap();
                            let range = get_lims::<M, A>(len);
                            let mut result = vec![true; M];
                            result[range].iter_mut().for_each(|r| {
                                *r = false;
                            });
                            result.try_into().unwrap()
                        })
                        .transpose_array();

                    let (result, _limits) = vg.padding_flag(&mut layouter, &vec_1)?;

                    for (r, e) in result.iter().zip(expected.iter()) {
                        let e: AssignedBit<F> = ng.assign(&mut layouter, *e)?;
                        ng.assert_equal(&mut layouter, &e, r)?;
                    }
                }

                TestOpts::Trim { trim_size: n_elems } => {
                    let vec_1: AssignedVector<F, AssignedNative<F>, M, A> =
                        vg.assign(&mut layouter, self.input_1.clone())?;

                    let result = vg.trim_beginning(&mut layouter, &vec_1, n_elems)?;

                    vg.assert_equal_to_fixed(&mut layouter, &result, self.input_2.clone())?;
                }
            }
            cost_measure_end(&mut layouter);

            ng.load_from_scratch(&mut layouter)
        }
    }

    fn run_eq_vec_test<F, const M: usize, const A: usize>(
        input_1: &[F],
        input_2: &[F],
        equal: bool,
        mutate_padding: bool,
        cost_model: bool,
    ) where
        F: CircuitField + FromUniformBytes<64> + Ord,
    {
        let circuit = TestCircuit::<F, M, A> {
            input_1: Value::known(input_1.to_vec()),
            input_2: input_2.to_vec(),
            opts: TestOpts::Eq {
                equal,
                mutate_padding,
            },
        };

        MockProver::run(&circuit, vec![vec![], vec![]]).unwrap().assert_satisfied();

        if cost_model {
            circuit_to_json(
                "Vector equality",
                format!("Vector equality check with M={M}").as_str(),
                circuit,
            );
        }
    }

    fn run_limit_vec_test<F, const M: usize, const A: usize>(input_1: &[F], cost_model: bool)
    where
        F: CircuitField + FromUniformBytes<64> + Ord,
    {
        let circuit = TestCircuit::<F, M, A> {
            input_1: Value::known(input_1.to_vec()),
            input_2: vec![],
            opts: TestOpts::Limits,
        };

        MockProver::run(&circuit, vec![vec![], vec![]]).unwrap().assert_satisfied();

        if cost_model {
            circuit_to_json(
                "Vector limits check",
                format!("Vector limit check with M={M}").as_str(),
                circuit,
            );
        }
    }

    fn run_padding_flags_test<F, const M: usize, const A: usize>(input_1: &[F], cost_model: bool)
    where
        F: CircuitField + FromUniformBytes<64> + Ord,
    {
        let circuit = TestCircuit::<F, M, A> {
            input_1: Value::known(input_1.to_vec()),
            input_2: vec![],
            opts: TestOpts::Padding,
        };

        MockProver::run(&circuit, vec![vec![], vec![]]).unwrap().assert_satisfied();

        if cost_model {
            circuit_to_json(
                "Vector padding flags.",
                format!("Vector padding flags with M={M}").as_str(),
                circuit,
            );
        }
    }

    fn run_trim_vec_test<F, const M: usize, const A: usize>(
        input_1: &[F],
        trim_size: usize,
        cost_model: bool,
    ) where
        F: CircuitField + FromUniformBytes<64> + Ord,
    {
        let input = input_1.to_vec();
        assert!(trim_size <= input.len());
        let circuit = TestCircuit::<F, M, A> {
            input_1: Value::known(input.clone()),
            input_2: input[trim_size..].to_vec(),
            opts: TestOpts::Trim { trim_size },
        };

        MockProver::run(&circuit, vec![vec![], vec![]]).unwrap().assert_satisfied();

        if cost_model {
            circuit_to_json(
                "Vector trim beginning.",
                format!("Vector trim_beginning with M={M}").as_str(),
                circuit,
            );
        }
    }

    #[test]
    fn vector_eq() {
        type F = midnight_curves::Fq;

        // Create a random number generator
        let mut rng = ChaCha12Rng::seed_from_u64(0xdeadcafe);
        let inputs = (0..100).map(|_| F::random(&mut rng)).collect::<Vec<_>>();

        // Equal vectors, different padding.
        run_eq_vec_test::<_, 128, 2>(&inputs, &inputs, true, true, true);
        run_eq_vec_test::<_, 126, 3>(&inputs, &inputs, true, true, false);

        // Equal vectors, equal padding.
        run_eq_vec_test::<_, 128, 2>(&inputs, &inputs, true, false, false);

        // Equal data, different length.
        run_eq_vec_test::<_, 128, 2>(&inputs[..80], &inputs[..81], false, false, false);

        // Different data.
        run_eq_vec_test::<_, 128, 2>(
            &[&[F::ZERO], &inputs[..80]].concat(),
            &[&[F::ONE], &inputs[..80]].concat(),
            false,
            false,
            false,
        );
    }

    #[test]
    fn vector_limits() {
        type F = midnight_curves::Fq;

        // Create a random number generator
        let mut rng = ChaCha12Rng::seed_from_u64(0xdeadcafe);
        let inputs = (0..100).map(|_| F::random(&mut rng)).collect::<Vec<_>>();

        // Test different alignments.
        run_limit_vec_test::<_, 128, 1>(&inputs, true);
        run_limit_vec_test::<_, 128, 2>(&inputs, false);
        run_limit_vec_test::<_, 126, 3>(&inputs, false);
        run_limit_vec_test::<_, 128, 4>(&inputs, false);
        run_limit_vec_test::<_, 130, 5>(&inputs, false);

        // Test edge cases.
        run_limit_vec_test::<_, 64, 2>(&inputs[..64], false);
        run_limit_vec_test::<F, 64, 2>(&[], false);
    }

    #[test]
    fn vector_padding_flags() {
        type F = midnight_curves::Fq;

        // Create a random number generator
        let mut rng = ChaCha12Rng::seed_from_u64(0xdeadcafe);
        let inputs = (0..100).map(|_| F::random(&mut rng)).collect::<Vec<_>>();

        run_padding_flags_test::<_, 128, 1>(&inputs, true);
        run_padding_flags_test::<_, 128, 2>(&inputs, false);
        run_padding_flags_test::<_, 126, 3>(&inputs, false);
        run_padding_flags_test::<_, 128, 64>(&inputs, false);
        run_padding_flags_test::<F, 128, 64>(&[], false);
        run_padding_flags_test::<F, 64, 16>(&inputs[..64], false);
    }

    #[test]
    fn vector_trim_beginning() {
        type F = midnight_curves::Fq;

        // Create a random number generator
        let mut rng = ChaCha12Rng::seed_from_u64(0xdeadcafe);
        let inputs = (0..100).map(|_| F::random(&mut rng)).collect::<Vec<_>>();

        // Test different alignments (under A).
        run_trim_vec_test::<_, 128, 64>(&[F::ONE, F::ONE], 1, true);
        run_trim_vec_test::<_, 128, 32>(&inputs, 0, false);
        run_trim_vec_test::<_, 128, 32>(&inputs, 1, false);
        run_trim_vec_test::<_, 128, 32>(&inputs, 2, false);
        run_trim_vec_test::<_, 128, 32>(&inputs, 3, false);
        run_trim_vec_test::<_, 128, 32>(&inputs, 4, false);
        run_trim_vec_test::<_, 128, 32>(&inputs, 5, false);
        run_trim_vec_test::<_, 128, 32>(&inputs, 30, false);
        run_trim_vec_test::<_, 128, 32>(&inputs, 31, false);

        // Above or equal to A.
        run_trim_vec_test::<_, 126, 3>(&inputs, 3, false);
        run_trim_vec_test::<_, 126, 3>(&inputs, 4, false);
        run_trim_vec_test::<_, 126, 3>(&inputs, 5, false);
        run_trim_vec_test::<_, 126, 3>(&inputs, 6, false);
        run_trim_vec_test::<_, 126, 3>(&inputs, 10, false);
        run_trim_vec_test::<_, 126, 3>(&inputs, 20, false);
        run_trim_vec_test::<_, 126, 3>(&inputs, 30, false);
        run_trim_vec_test::<_, 126, 3>(&inputs, 40, false);

        // Edge case: offset of original vector = 0;
        run_trim_vec_test::<_, 128, 32>(&inputs[..96], 23, false);

        // Edge case: full vector;
        run_trim_vec_test::<_, 64, 32>(&inputs[..64], 20, false);

        // Edge case: full vector, trim all elements.
        run_trim_vec_test::<_, 64, 32>(&inputs[..64], 64, false);

        // The particular case of the credentials:
        run_trim_vec_test::<_, 128, 64>(&inputs, 39, false);
    }
}
