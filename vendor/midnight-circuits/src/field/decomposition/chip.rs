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

//! The P2RDecomposition chip perfoming the in-circuit operations

use std::{collections::HashMap, marker::PhantomData};

use midnight_proofs::{
    circuit::{Chip, Layouter, Value},
    plonk::{ConstraintSystem, Error},
};
use num_traits::Zero;

use super::{
    cpu_utils::{compute_optimal_limb_sizes, process_limb_sizes},
    instructions::CoreDecompositionInstructions,
    pow2range::{Pow2RangeChip, Pow2RangeConfig},
};
use crate::{
    field::{
        decomposition::cpu_utils::{
            decompose_in_variable_limbsizes, variable_limbsize_coefficients,
        },
        NativeChip, NativeConfig,
    },
    types::AssignedNative,
    utils::ComposableChip,
    CircuitField,
};

#[derive(Clone, Debug)]
/// A decomposition config consists of a NativeConfig and a Pow2RangeConfig. It
/// assumes that the chips share the lookup enabled columns.
pub struct P2RDecompositionConfig {
    pub(crate) native_config: NativeConfig,
    pub(crate) pow2range_config: Pow2RangeConfig,
}

impl P2RDecompositionConfig {
    /// Creates the config from the configs of a native and a pow2range chips.
    ///
    /// It assumes that the advice columns of the pow2range_chip are exactly
    /// advice_cols[1..`ZkStdLibArch::nr_pow2range_cols`+1] of the
    /// native chip.
    ///
    /// # Panics
    ///
    /// If the above condition does not hold.
    pub fn new(native_config: &NativeConfig, pow2range_config: &Pow2RangeConfig) -> Self { unreachable!() 













}

    /// Returns the native config used for the decomposition config
    pub fn native_config(&self) -> &NativeConfig { unreachable!() 

}

    /// Returns the pow2range config used for the decomposition config
    pub fn pow2range_config(&self) -> &Pow2RangeConfig { unreachable!() 

}
}

#[derive(Clone, Debug)]
/// A decomposition chip
pub struct P2RDecompositionChip<F: CircuitField> {
    // a hash map that contains the optimal (in number of rows) limb decomposition of a number
    // that is a power of two. Check
    // [compute_optimal_limb_sizes](cpu_utils::compute_optimal_limb_sizes) for more information on
    // this hash map
    opt_limbs: HashMap<i32, Vec<Vec<usize>>>,
    config: P2RDecompositionConfig,
    // the maximum limb length supported by the Pow2Range lookup
    max_bit_len: usize,
    native_chip: NativeChip<F>,
    pow2range_chip: Pow2RangeChip<F>,
    _marker: PhantomData<F>,
}

impl<F: CircuitField> Chip<F> for P2RDecompositionChip<F> {
    type Config = P2RDecompositionConfig;
    type Loaded = ();

    fn config(&self) -> &Self::Config { unreachable!() 

}

    fn loaded(&self) -> &Self::Loaded { unreachable!() 

}
}

impl<F: CircuitField> ComposableChip<F> for P2RDecompositionChip<F> {
    type SharedResources = (NativeConfig, Pow2RangeConfig);

    type InstructionDeps = usize;

    /// Creates the chips given the two sub-chips it consists of
    fn new(config: &Self::Config, &max_bit_len: &usize) -> Self { unreachable!() 




















}

    fn configure(
        _meta: &mut ConstraintSystem<F>,
        shared_resources: &Self::SharedResources,
    ) -> Self::Config {
        Self::Config {
            native_config: shared_resources.0.clone(),
            pow2range_config: shared_resources.1.clone(),
        }
    }

    fn load(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> { unreachable!() 

}
}
impl<F: CircuitField> P2RDecompositionChip<F> {
    /// Gives direct access to the NativeChip
    pub fn native_chip(&self) -> &NativeChip<F> { unreachable!() 

}

    /// Gives direct access to the Pow2RangeChip
    pub fn pow2range_chip(&self) -> &Pow2RangeChip<F> { unreachable!() 

}
}

impl<F: CircuitField> P2RDecompositionChip<F> {
    /// Takes a `Value<F>` and decomposes it in limbs according to the given
    /// `limb_sizes`. It then assigns those limbs and range-checks them.
    /// It also adds the limbs, returning an `AssignedNative<F>` encoding the
    /// initial value, but guaranteed to be range-checked in the range induced
    /// by the limbs.
    ///
    /// The assigned limbs are returned as a second argument, for testing
    /// purposes only.
    ///
    /// More concretely, it decomposes a field element in variable limbs sizes:
    /// given x in F and a slice `limb_sizes` that represents bit lengths,
    /// it returns [a_1, ..., a_m] such that:
    ///      (1) x = sum c_i a_i
    ///      (2) 0 <= a_i < 2^{limbs_size{i}}
    ///      (3) c_i = 2^{sum_{j=1}^{i-1} limb_sizes\[i\]}
    ///             if limb_sizes\[i\]>0 and 0 otherwise.
    /// This allows us to not restrict the corresponding a_i to equal 0
    ///
    ///  It assumes that the following about the limbs:
    ///  - all limbs are all smaller than or equal to self.max_bit_len
    ///  - the total number of limbs is a multiple of
    ///    `ZkStdLibArch::nr_pow2range_cols`
    ///  - each `ZkStdLibArch::nr_pow2range_cols` - chunk consists of a single
    ///    limb_bit_size and possibly zeros, the latter coming always at the end
    ///
    ///  # Panics
    ///
    ///  - if the field element cannot be represented with limb_sizes
    ///  - if the limb sizes are not correct.
    pub(crate) fn decompose_core(
        &self,
        layouter: &mut impl Layouter<F>,
        x: Value<F>,
        limb_sizes: &[usize],
    ) -> Result<(AssignedNative<F>, Vec<AssignedNative<F>>), Error> { unreachable!() 





























































































}
}

impl<F: CircuitField> CoreDecompositionInstructions<F> for P2RDecompositionChip<F> {
    // TODO: This can be further optimized by parallelizing lookups for the
    // decomposed limbs. Perhaps using a function for optimal decomposing
    // multiple terms?
    fn decompose_fixed_limb_size(
        &self,
        layouter: &mut impl Layouter<F>,
        x: &AssignedNative<F>,
        bit_length: usize,
        limb_size: usize,
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 


























































































}

    fn assign_less_than_pow2(
        &self,
        layouter: &mut impl Layouter<F>,
        value: Value<F>,
        bit_length: usize,
    ) -> Result<AssignedNative<F>, Error> { unreachable!() 

















}

    fn assign_many_small(
        &self,
        layouter: &mut impl Layouter<F>,
        values: &[Value<F>],
        bit_length: usize,
    ) -> Result<Vec<AssignedNative<F>>, Error> { unreachable!() 



































}
}
