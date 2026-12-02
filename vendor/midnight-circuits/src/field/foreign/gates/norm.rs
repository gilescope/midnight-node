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

use std::ops::Rem;

use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::{Advice, Column, ConstraintSystem, Constraints, Error, Expression, Selector},
    poly::Rotation,
};
use num_bigint::{BigInt as BI, ToBigInt};
use num_traits::One;

use crate::{
    field::foreign::{
        params::FieldEmulationParams,
        util::{
            bi_to_limbs, compute_u, compute_vj, get_advice_vec, get_identity_auxiliary_bounds,
            sum_bigints, sum_exprs, urem,
        },
        well_formed_log2_bounds,
    },
    instructions::RangeCheckInstructions,
    types::{AssignedField, AssignedNative},
    utils::util::bigint_to_fe,
    CircuitField,
};

/// Foreign-Field Normalization configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NormConfig {
    q_norm: Selector,
    u_bounds: (BI, BI),
    vs_bounds: Vec<(BI, BI)>,
    x_cols: Vec<Column<Advice>>,
    z_cols: Vec<Column<Advice>>,
}

impl NormConfig {
    /// Checks that the FieldEmulationParams are sound for implementing the
    /// normalization procedure, a mechanism that makes a emulated field element
    /// well-formed as long as their limb bounds have a moderate size, i.e.
    /// they are smaller (in absolute value) than P::max_limb_bound().
    /// (A emulated field element is well-formed if its limbs are in the range
    /// [0, base).) Returns (k_min, u_max), {(lj_min, vj_max)}_j, which are
    /// parameters involved in the identities enforced by the ModArith
    /// normalization custom gate. We refer to the implementation of this
    /// function for explanations on what such values represent.
    ///
    /// The `nb_parallel_range_checks` and `max_bit_len` parameters describe
    /// the range-check decomposition chip: how many lookups run in parallel
    /// per row and the maximum bit-length each lookup supports. They are used
    /// to pick range-check-friendly bounds (powers of two whose bit count
    /// aligns well with the chip's parallel lookup structure).
    pub fn bounds<F, K, P>(
        nb_parallel_range_checks: usize,
        max_bit_len: u32,
    ) -> ((BI, BI), Vec<(BI, BI)>)
    where
        F: CircuitField,
        K: CircuitField,
        P: FieldEmulationParams<F, K>,
    {
        let base = BI::from(2).pow(P::LOG2_BASE);
        let nb_limbs = P::NB_LIMBS;
        let moduli = P::moduli();
        let max_limb_bound = P::max_limb_bound();
        let base_powers = P::base_powers();

        // Let x be the possibly non-well-formed emulated field element to be normalized
        // and let z be its normal form.
        //
        // Note that x := 1 + sum_i base^i x_i, and that z is defined analogously.
        //
        // The limbs of x are guaranteed to be within the range [-max_limb_bound,
        // max_limb_bound]. On the other hand, the limbs of z will be asserted to be
        // in the range [0, base). We enforce x - z = 0 (mod m) with equation:
        //  sum_shifted_x - sum_z - sum_shifts = k * m
        //
        // where
        //   sum_shifted_x := sum_i base_power_i * (x_i + max_limb_bound) .
        //           sum_z := sum_i base_power_i * z_i .
        //      sum_shifts := sum_i base_power_i * max_limb_bound
        //
        // The shifts of max_limb_bound are introduced to correct any wrap-arounds over
        // the native modulus due to negative vaues of x_i.
        // Note that (x_i + max_limb_bound) is guaranteed to be in the range
        // [0, 2 * max_limb_bound].

        let shifts = vec![max_limb_bound; nb_limbs as usize];
        let sum_shifts = sum_bigints(&base_powers, &shifts);
        let max_sum_shifted_x = &sum_shifts + &sum_shifts;
        let z_limbs_max = vec![&base - BI::one(); nb_limbs as usize];
        let max_sum_z = sum_bigints(&base_powers, &z_limbs_max);
        let expr_min = -&max_sum_z - &sum_shifts;
        let expr_max = &max_sum_shifted_x - &sum_shifts;
        let expr_bounds = (expr_min, expr_max);

        let expr_mj_bounds: Vec<_> = moduli
            .iter()
            .map(|mj| {
                let base_powers_mj = base_powers.iter().map(|b| b.rem(mj)).collect::<Vec<_>>();
                let sum_shifts_mj = sum_bigints(&base_powers_mj, &shifts);
                let max_sum_shifted_x_mj = &sum_shifts_mj + &sum_shifts_mj;
                let max_sum_z_mj = sum_bigints(&base_powers_mj, &z_limbs_max);
                let expr_mj_min = -&max_sum_z_mj - urem(&sum_shifts, mj);
                let expr_mj_max = &max_sum_shifted_x_mj - urem(&sum_shifts, mj);
                (expr_mj_min, expr_mj_max)
            })
            .collect();
        get_identity_auxiliary_bounds::<F, K>(
            "normalization",
            &moduli,
            expr_bounds,
            &expr_mj_bounds,
            nb_parallel_range_checks,
            max_bit_len,
        )
    }

    /// Configures the foreign normalization chip
    pub fn configure<F, K, P>(
        meta: &mut ConstraintSystem<F>,
        x_cols: &[Column<Advice>],
        z_cols: &[Column<Advice>],
        nb_parallel_range_checks: usize,
        max_bit_len: u32,
    ) -> NormConfig
    where
        F: CircuitField,
        K: CircuitField,
        P: FieldEmulationParams<F, K>,
    {
        let m = &K::modulus().to_bigint().unwrap();
        let nb_limbs = P::NB_LIMBS;
        let base_powers = P::base_powers();
        let moduli = P::moduli();
        let max_limb_bound = P::max_limb_bound();

        let ((k_min, u_max), vs_bounds) =
            Self::bounds::<F, K, P>(nb_parallel_range_checks, max_bit_len);

        let q_norm = meta.selector();

        // The layout is in two rows:
        // | x0 ... xk | z0 ... zk   |  <- selector enabled here
        // |           | u v0 ... vl |

        meta.create_gate("Foreign-field normalization", |meta| {
            let xs = get_advice_vec(meta, x_cols, Rotation::cur());
            let zs = get_advice_vec(meta, z_cols, Rotation::cur());
            let u = meta.query_advice(z_cols[0], Rotation::next());
            let vs = get_advice_vec(meta, &z_cols[1..=vs_bounds.len()], Rotation::next());

            let shift = Expression::Constant(bigint_to_fe::<F>(&max_limb_bound));
            let shifted_x = xs.iter().map(|x| x + &shift).collect::<Vec<_>>();
            let shifts = vec![max_limb_bound; nb_limbs as usize];
            let sum_shifts = sum_bigints(&base_powers, &shifts);

            //  sum_shifted_x - sum_z - sum_shifts - (u + k_min) * m = 0
            let native_id = sum_exprs::<F>(&base_powers, &shifted_x)
                - sum_exprs::<F>(&base_powers, &zs)
                - Expression::Constant(bigint_to_fe::<F>(&sum_shifts))
                - (&u + Expression::Constant(bigint_to_fe::<F>(&k_min)))
                    * Expression::Constant(bigint_to_fe::<F>(m));

            //  vs_norm_bounds may be shorter than moduli
            let mut moduli_ids = moduli
                .iter()
                .zip(vs)
                .zip(vs_bounds.iter())
                .map(|((mj, vj), vj_bounds)| {
                    let (lj_min, _vj_max) = vj_bounds;
                    let base_powers_mj = base_powers.iter().map(|b| b.rem(mj)).collect::<Vec<_>>();
                    //  sum_shifted_x_mj - sum_z_mj - sum_shifts % mj - u * (m % mj) - (k_min * m) %
                    // mj - (vj + lj_min) * mj = 0
                    sum_exprs::<F>(&base_powers_mj, &shifted_x)
                        - sum_exprs::<F>(&base_powers_mj, &zs)
                        - Expression::Constant(bigint_to_fe::<F>(&urem(&sum_shifts, mj)))
                        - &u * Expression::Constant(bigint_to_fe::<F>(&urem(m, mj)))
                        - Expression::Constant(bigint_to_fe::<F>(&urem(&(&k_min * m), mj)))
                        - (vj + Expression::Constant(bigint_to_fe::<F>(lj_min)))
                            * Expression::Constant(bigint_to_fe::<F>(mj))
                })
                .collect::<Vec<_>>();
            moduli_ids.push(native_id);

            Constraints::with_selector(q_norm, moduli_ids)
        });

        NormConfig {
            q_norm,
            u_bounds: (k_min, u_max),
            vs_bounds,
            x_cols: x_cols.to_vec(),
            z_cols: z_cols.to_vec(),
        }
    }
}

/// Normalizes AssignedField x, returning the limbs of a well-formed equivalent
/// integer.
pub fn normalize<F, K, P, RangeGadget>(
    layouter: &mut impl Layouter<F>,
    x: &AssignedField<F, K, P>,
    norm_config: &NormConfig,
    range_gadget: &RangeGadget,
) -> Result<Vec<AssignedNative<F>>, Error>
where
    F: CircuitField,
    K: CircuitField,
    P: FieldEmulationParams<F, K>,
    RangeGadget: RangeCheckInstructions<F, AssignedNative<F>>,
{ unreachable!() 



























































































































}
