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

//! This module contains the `Base64Chip`, which implements Base64 decoding
//! instructions.
//!
//! In particular, this chip will be used to decode credentials. As such, it is
//! assumed that the input data is signed by a trusted party and therefore it is
//! well formed. This means that the decoding instructions do not enforce the
//! validity of the base64 input (i.e. the padding format).
//!
//! The instructions ensure that inputs that agree with the base64 specification
//! decode correctly.

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Chip, Layouter, Value},
    plonk::{Advice, Column, Error, Expression, Selector, TableColumn},
    poly::Rotation,
};

use crate::{
    field::{decomposition::chip::P2RDecompositionChip, AssignedNative, NativeChip, NativeGadget},
    instructions::{
        base64::{Base64VarInstructions, Base64Vec},
        ArithInstructions, AssignmentInstructions, Base64Instructions, ControlFlowInstructions,
        DecompositionInstructions, EqualityInstructions, RangeCheckInstructions,
        VectorInstructions, ZeroInstructions,
    },
    types::{AssignedByte, AssignedVector, InnerValue},
    utils::ComposableChip,
    vec::vector_gadget::VectorGadget,
};

/// Number of advice columns in [Base64Chip].
pub const NB_BASE64_ADVICE_COLS: usize = 4;

#[derive(Clone, Debug)]
/// Config for Base64Chip.
pub struct Base64Config {
    advice_cols: [Column<Advice>; NB_BASE64_ADVICE_COLS],

    lookup_sel: Selector,
    // Base64 table.
    t_char: TableColumn,
    t_val: TableColumn,
}

// Native gadget type abbreviation.
type NG<F> = NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>>;

// Contains 4 Base64 characters as bytes.
type B64Chunk<F> = [AssignedByte<F>; 4];

// Contains 4 ASCII characters as bytes.
type AsciiChunk<F> = [AssignedByte<F>; 3];

// Table padding for the lookup. This is different from the base64 padding '='.
// It needs to agree with the value of ASCII_ZERO.
pub(crate) const ALT_PAD: char = super::table::BASE64_TABLE[0].0;

#[cfg(test)]
const ASCII_ZERO: char = super::table::BASE64_TABLE[0].1 as char;

const B64_PAD: char = '=';

#[derive(Debug, Clone)]
/// Base64Chip capable of decoding base64 encoded strings.
pub struct Base64Chip<F>
where
    F: PrimeField,
{
    config: Base64Config,
    vector_gadget: VectorGadget<F>,
    native_gadget: NG<F>,
}

impl<F: PrimeField> Base64Instructions<F> for Base64Chip<F> {
    fn decode_base64url(
        &self,
        layouter: &mut impl Layouter<F>,
        b64url_input: &[AssignedByte<F>],
        padded: bool,
    ) -> Result<Vec<AssignedByte<F>>, Error> { unreachable!() 


}

    fn decode_base64(
        &self,
        layouter: &mut impl Layouter<F>,
        b64_input: &[AssignedByte<F>],
        padded: bool,
    ) -> Result<Vec<AssignedByte<F>>, Error> { unreachable!() 



























}
}

impl<F: PrimeField, const M: usize, const A: usize> Base64VarInstructions<F, M, A>
    for Base64Chip<F>
{
    fn assign_var_base64(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<Vec<u8>>,
    ) -> Result<Base64Vec<F, M, A>, Error> { unreachable!() 























}

    fn base64_from_vec(
        &self,
        layouter: &mut impl Layouter<F>,
        vec: &AssignedVector<F, AssignedByte<F>, M, A>,
    ) -> Result<Base64Vec<F, M, A>, Error> { unreachable!() 
















}

    fn var_decode_base64url<const M_OUT: usize, const A_OUT: usize>(
        &self,
        layouter: &mut impl Layouter<F>,
        b64url_input: &Base64Vec<F, M, A>,
    ) -> Result<AssignedVector<F, AssignedByte<F>, M_OUT, A_OUT>, Error> { unreachable!() 








}

    fn var_decode_base64<const M_OUT: usize, const A_OUT: usize>(
        &self,
        layouter: &mut impl Layouter<F>,
        b64_input: &Base64Vec<F, M, A>,
    ) -> Result<AssignedVector<F, AssignedByte<F>, M_OUT, A_OUT>, Error> { unreachable!() 































}
}

impl<F: PrimeField> Base64Chip<F> {
    /// Converts a Base64URL encoded strig into a Base64 sstring.
    /// It does so by substituting '-' for '+' and '_' for '/',
    /// leaving the rest of characters unchanged.
    fn url_to_standard(
        &self,
        layouter: &mut impl Layouter<F>,
        b64url_input: &[AssignedByte<F>],
    ) -> Result<Vec<AssignedByte<F>>, Error> { unreachable!() 















}

    /// Process the last chunk, which may have 0, 1 or 2 characters of padding.
    /// The padding characters, if present, are removed and substituted by
    /// ALT_PAD, the base_64 character that will result in the ASCII_ZERO
    /// character.
    fn process_padded_chunk(
        &self,
        layouter: &mut impl Layouter<F>,
        b64_input: &B64Chunk<F>,
    ) -> Result<B64Chunk<F>, Error> { unreachable!() 
















}

    /// Receives an incomplete chunk and returns it filled with circuit padding
    /// until it reaches full chunk length: 4.
    fn pad(
        &self,
        layouter: &mut impl Layouter<F>,
        b64_input: &[AssignedByte<F>],
    ) -> Result<B64Chunk<F>, Error> { unreachable!() 





}

    /// Receives 2 12-bit values, where each value represents a pair base64
    /// characters. Returns a vector of 3 [AssignedByte] with each symbol
    /// values. These values are guaranteed to be in the range [0, 2^8).
    fn val_to_ascii_chunk(
        &self,
        layouter: &mut impl Layouter<F>,
        b64_input: &[AssignedNative<F>; 2],
    ) -> Result<AsciiChunk<F>, Error> { unreachable!() 










}

    /// Receives 4 ascii characters as [AssignedByte] representing a base64
    /// string. Returns a 2 [AssignedNative] with the value of each pair.
    /// These values are guaranteed to be in the range [0, 2^12).
    fn base64_to_val_chunk(
        &self,
        layouter: &mut impl Layouter<F>,
        b64_input: &B64Chunk<F>,
    ) -> Result<[AssignedNative<F>; 2], Error> { unreachable!() 




















































}
}

impl<F: PrimeField> Chip<F> for Base64Chip<F> {
    type Config = Base64Config;

    type Loaded = ();

    fn config(&self) -> &Self::Config { unreachable!() 

}

    fn loaded(&self) -> &Self::Loaded { unreachable!() 

}
}

impl<F: PrimeField> ComposableChip<F> for Base64Chip<F> {
    type SharedResources = [Column<Advice>; NB_BASE64_ADVICE_COLS];
    type InstructionDeps = NG<F>;

    fn new(config: &Self::Config, sub_chips: &Self::InstructionDeps) -> Self {
        Self {
            config: config.clone(),
            native_gadget: sub_chips.clone(),
            vector_gadget: VectorGadget::new(sub_chips),
        }
    }

    fn configure(
        meta: &mut midnight_proofs::plonk::ConstraintSystem<F>,
        shared_resources: &Self::SharedResources,
    ) -> Self::Config {
        let advice_cols = *shared_resources;
        let lookup_sel = meta.complex_selector();

        // Lookup table columns.
        let t_char = meta.lookup_table_column();
        let t_val = meta.lookup_table_column();

        meta.lookup("Base64 lookup", |meta| {
            let s = meta.query_selector(lookup_sel);

            // Each row decodes 2 characters. The first 2 columns contain
            // the characters. The third column contains their combined value as:
            //  char_1 * (2^6) + char_2
            //
            // |characters | value |
            // |-----|-----|-------|
            // | A   | B   | 0x01  |
            // |-----|-----|-------|

            let col_1 = meta.query_advice(advice_cols[0], Rotation::cur());
            let col_2 = meta.query_advice(advice_cols[1], Rotation::cur());
            let characters = col_1 * Expression::from(1 << 8) + col_2;

            let value = meta.query_advice(advice_cols[2], Rotation::cur());

            // Default value for the deactivated lookup.
            let default_char = Expression::from(super::table::two_entry_default());

            vec![
                (
                    s.clone() * characters + (Expression::from(1) - s.clone()) * default_char,
                    t_char,
                ),
                (s.clone() * value, t_val),
            ]
        });
        Base64Config {
            advice_cols,
            lookup_sel,
            t_char,
            t_val,
        }
    }

    fn load(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        layouter.assign_table(
            || "Base64 table",
            |mut table| {
                for (offset, (char, val)) in super::table::two_entry_table().into_iter().enumerate()
                {
                    let char = Value::known(F::from(char as u64));
                    let val = Value::known(F::from(val as u64));
                    table.assign_cell(|| "t_char", self.config.t_char, offset, || char)?;
                    table.assign_cell(|| "t_val", self.config.t_val, offset, || val)?;
                }
                Ok(())
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use std::marker::PhantomData;

    use midnight_proofs::{
        circuit::SimpleFloorPlanner,
        dev::MockProver,
        plonk::{Circuit, ConstraintSystem},
    };

    use super::*;
    use crate::{
        field::decomposition::chip::P2RDecompositionConfig,
        instructions::{AssertionInstructions, AssignmentInstructions},
        testing_utils::FromScratch,
        vec::vector_gadget::VectorGadget,
    };

    type Fp = midnight_curves::Fq;

    struct TestCircuit<F: PrimeField> {
        input: Vec<u8>,  // base64 encoded string
        output: Vec<u8>, // decoded string
        options: TestOptions,
        _marker: PhantomData<F>,
    }

    #[derive(Clone, Copy, Debug)]
    struct TestOptions {
        input_pad: bool,
        url_safe: bool,
        variable: bool,
    }

    impl<F: PrimeField> TestCircuit<F> {
        fn new(input: &[u8], output: &[u8], options: TestOptions) -> Self {
            debug_assert_eq!(input.len() % 4 == 0, options.input_pad);
            // Pad output to a multiple of 3.
            let mut padded_out = output.to_vec();

            match output.len() % 3 {
                2 => padded_out.append(&mut [ASCII_ZERO as u8].to_vec()),
                1 => padded_out.append(&mut [ASCII_ZERO as u8, ASCII_ZERO as u8].to_vec()),
                _ => (),
            }

            debug_assert_eq!(input.len().div_ceil(4) * 3, padded_out.len());
            Self {
                input: input.to_vec(),
                output: padded_out,
                options,
                _marker: PhantomData,
            }
        }
    }

    impl<F: PrimeField> Circuit<F> for TestCircuit<F> {
        type Config = (P2RDecompositionConfig, Base64Config);
        type FloorPlanner = SimpleFloorPlanner;
        type Params = ();

        fn without_witnesses(&self) -> Self {
            Self {
                input: vec![],
                output: vec![],
                options: TestOptions {
                    input_pad: true,
                    url_safe: false,
                    variable: false,
                },
                _marker: PhantomData,
            }
        }

        fn configure(meta: &mut ConstraintSystem<F>) -> Self::Config {
            let committed_instance_column = meta.instance_column();
            let instance_column = meta.instance_column();
            let ng_config = NativeGadget::configure_from_scratch(
                meta,
                &[committed_instance_column, instance_column],
            );
            let sr =
                &ng_config.native_config.value_cols[..NB_BASE64_ADVICE_COLS].try_into().unwrap();
            let b64_config = Base64Chip::configure(meta, sr);

            (ng_config, b64_config)
        }

        fn synthesize(
            &self,
            config: Self::Config,
            mut layouter: impl Layouter<F>,
        ) -> Result<(), Error> {
            let options = &self.options;

            // Create chips.
            let ng: NG<F> = NativeGadget::new_from_scratch(&config.0);
            let vg = VectorGadget::new(&ng);
            let b64_chip = Base64Chip::new(&config.1, &ng);

            if options.variable {
                // Variable length.
                let assigned_in_var: Base64Vec<F, 1024, 4> =
                    b64_chip.assign_var_base64(&mut layouter, Value::known(self.input.clone()))?;
                let ret_var: AssignedVector<F, AssignedByte<F>, 768, 3> = if options.url_safe {
                    b64_chip.var_decode_base64url(&mut layouter, &assigned_in_var)
                } else {
                    b64_chip.var_decode_base64(&mut layouter, &assigned_in_var)
                }?;
                vg.assert_equal_to_fixed(&mut layouter, &ret_var, self.output.clone())?;
            } else {
                // Fixed length.
                let input_vals: Vec<Value<u8>> =
                    self.input.clone().into_iter().map(Value::known).collect();

                let output_vals: Vec<Value<u8>> =
                    self.output.clone().into_iter().map(Value::known).collect();

                let assigned_in: Vec<AssignedByte<F>> =
                    ng.assign_many(&mut layouter, &input_vals)?;
                let assigned_out: Vec<AssignedByte<F>> =
                    ng.assign_many(&mut layouter, &output_vals)?;
                let ret = if options.url_safe {
                    b64_chip.decode_base64url(&mut layouter, &assigned_in, options.input_pad)?
                } else {
                    b64_chip.decode_base64(&mut layouter, &assigned_in, options.input_pad)?
                };
                assert_eq!(assigned_out.len(), ret.len());
                for (a, b) in assigned_out.iter().zip(ret.iter()) {
                    ng.assert_equal(&mut layouter, a, b)?;
                }
            }

            ng.load_from_scratch(&mut layouter)?;
            b64_chip.load(&mut layouter)
        }
    }

    #[test]
    fn test_b64chip() {
        let k = 13;

        let b64_input: &[u8] = b"QWxsIHRoYXQgaXMgZ29sZCBkb2VzIG5vdCBnbGl0dGVyLApOb3QgYWxsIHRob3NlIHdobyB3YW5kZXIgYXJlIGxvc3Q7ClRoZSBvbGQgdGhhdCBpcyBzdHJvbmcgZG9lcyBub3Qgd2l0aGVyLApEZWVwIHJvb3RzIGFyZSBub3QgcmVhY2hlZCBieSB0aGUgZnJvc3QuCiAtIEouUi5SLiBUb2xraWVuLCAxOTU0";
        #[rustfmt::skip]
        let output: &[u8] =
          b"All that is gold does not glitter,
Not all those who wander are lost;
The old that is strong does not wither,
Deep roots are not reached by the frost.
 - J.R.R. Tolkien, 1954";

        let options = TestOptions {
            input_pad: true,
            url_safe: false,
            variable: false,
        };

        let circuit = TestCircuit::<Fp>::new(b64_input, output, options);

        let public_inputs = vec![vec![], vec![]];
        let prover = match MockProver::run(k, &circuit, public_inputs) {
            Ok(prover) => prover,
            Err(e) => panic!("{e:#?}"),
        };

        assert_eq!(prover.verify(), Ok(()));
    }

    #[test]
    fn test_urlsafe_b64chip() {
        let k = 13;

        let b64_input: &[u8] = b"VVJMU2FmZSB0ZXN0OiA_Pz8gPz8-Lg==";
        let output: &[u8] = b"URLSafe test: ??? ??>.";

        let options = TestOptions {
            input_pad: true,
            url_safe: true,
            variable: false,
        };

        let circuit = TestCircuit::<Fp>::new(b64_input, output, options);

        let public_inputs = vec![vec![], vec![]];
        let prover = match MockProver::run(k, &circuit, public_inputs) {
            Ok(prover) => prover,
            Err(e) => panic!("{e:#?}"),
        };

        assert_eq!(prover.verify(), Ok(()));
    }

    #[test]
    fn test_b64chip_w_padding() {
        let k = 13;

        let b64_input: &[u8] = b"QWxsIHRoYXQgaXMgZ29sZCBkb2VzIG5vdCBnbGl0dGVyLA==";
        let b64_input_bad: &[u8] = b"QWxsIHRoYXQgaXMgZ29sZCBkb2VzIG5vdCBnbGl0dGVyLA=A";
        let output: &[u8] = b"All that is gold does not glitter,";

        let options = TestOptions {
            input_pad: true,
            url_safe: false,
            variable: false,
        };

        let circuit = TestCircuit::<Fp>::new(b64_input, output, options);
        let circuit_bad = TestCircuit::<Fp>::new(b64_input_bad, output, options);

        let public_inputs = vec![vec![], vec![]];
        let prover = match MockProver::run(k, &circuit, public_inputs) {
            Ok(prover) => prover,
            Err(e) => panic!("{e:#?}"),
        };

        assert_eq!(prover.verify(), Ok(()));

        let public_inputs = vec![vec![], vec![]];
        let prover = match MockProver::run(k, &circuit_bad, public_inputs) {
            Ok(prover) => prover,
            Err(e) => panic!("{e:#?}"),
        };
        assert!(prover.verify().is_err());
    }

    #[test]
    fn test_b64chip_truncated() {
        let k = 13;

        let b64_input: &[u8] = b"QWxsIHRoYXQgaXMgZ29sZCBkb2VzIG5vdCBnbGl0dGVyLA";
        let output: &[u8] = b"All that is gold does not glitter,";

        let options = TestOptions {
            input_pad: false,
            url_safe: false,
            variable: false,
        };
        let circuit = TestCircuit::<Fp>::new(b64_input, output, options);

        let public_inputs = vec![vec![], vec![]];
        let prover = match MockProver::run(k, &circuit, public_inputs) {
            Ok(prover) => prover,
            Err(e) => panic!("{e:#?}"),
        };

        assert_eq!(prover.verify(), Ok(()));
    }

    #[test]
    fn test_b64chip_variable() {
        let k = 13;

        let b64_input: &[u8] = b"QWxsIHRoYXQgaXMgZ29sZCBkb2VzIG5vdCBnbGl0dGVyLApOb3QgYWxsIHRob3NlIHdobyB3YW5kZXIgYXJlIGxvc3Q7ClRoZSBvbGQgdGhhdCBpcyBzdHJvbmcgZG9lcyBub3Qgd2l0aGVyLApEZWVwIHJvb3RzIGFyZSBub3QgcmVhY2hlZCBieSB0aGUgZnJvc3QuCiAtIEouUi5SLiBUb2xraWVuLCAxOTU0";
        #[rustfmt::skip]
        let output: &[u8] =
          b"All that is gold does not glitter,
Not all those who wander are lost;
The old that is strong does not wither,
Deep roots are not reached by the frost.
 - J.R.R. Tolkien, 1954";

        let options = TestOptions {
            input_pad: true,
            url_safe: false,
            variable: true,
        };

        let circuit = TestCircuit::<Fp>::new(b64_input, output, options);

        let public_inputs = vec![vec![], vec![]];
        let prover = match MockProver::run(k, &circuit, public_inputs) {
            Ok(prover) => prover,
            Err(e) => panic!("{e:#?}"),
        };

        assert_eq!(prover.verify(), Ok(()));
    }

    #[test]
    fn test_urlsafe_b64chip_variable() {
        let k = 14;

        let b64_input: &[u8] = b"VVJMU2FmZSB0ZXN0OiA_Pz8gPz8-Lg==";
        let output: &[u8] = b"URLSafe test: ??? ??>.";

        let options = TestOptions {
            input_pad: true,
            url_safe: true,
            variable: true,
        };

        let circuit = TestCircuit::<Fp>::new(b64_input, output, options);

        let public_inputs = vec![vec![], vec![]];
        let prover = match MockProver::run(k, &circuit, public_inputs) {
            Ok(prover) => prover,
            Err(e) => panic!("{e:#?}"),
        };

        assert_eq!(prover.verify(), Ok(()));
    }
}
