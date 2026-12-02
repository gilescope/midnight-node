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

use std::{marker::PhantomData, ops::Rem};

use midnight_proofs::{
    circuit::{Chip, Layouter, Value},
    plonk::{Column, ConstraintSystem, Constraints, Error, Expression, Fixed, Selector},
    poly::Rotation,
};
use num_bigint::{BigInt as BI, ToBigInt};
use num_traits::One;

use crate::{
    ecc::curves::CircuitCurve,
    field::foreign::{
        params::FieldEmulationParams,
        util::{
            compute_u, compute_vj, get_advice_vec, get_identity_auxiliary_bounds, pair_wise_prod,
            sum_bigints, sum_exprs, urem,
        },
        FieldChip, FieldChipConfig,
    },
    instructions::NativeInstructions,
    types::AssignedField,
    utils::util::bigint_to_fe,
    CircuitField,
};

/// Foreign-field custom gate for point addition on twisted Edwards curves.
///
/// The gate enforces the identity `x * (1 ± w) = y + z mod m`, where the
/// sign is controlled by a fixed column (`+1` or `-1`) called `sign_col`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdditionConfig<C: CircuitCurve> {
    q: Selector,
    u_bounds: (BI, BI),
    vs_bounds: Vec<(BI, BI)>,
    sign_col: Column<Fixed>,
    _marker: PhantomData<C>,
}

impl<C: CircuitCurve> AdditionConfig<C> {
    /// Checks that the FieldEmulationParams are sound for implementing the
    /// addition assertion. Returns (k_min, u_max), {(lj_min, vj_max)}_j, which
    /// are parameters involved in the identities enforced by the ModArith
    /// custom gate. We refer to the implementation of this function for
    /// explanations on what such values represent.
    pub fn bounds<F, P>(
        nb_parallel_range_checks: usize,
        max_bit_len: u32,
    ) -> ((BI, BI), Vec<(BI, BI)>)
    where
        F: CircuitField,
        P: FieldEmulationParams<F, C::Base>,
    {
        let base = BI::from(2).pow(P::LOG2_BASE);
        let nb_limbs = P::NB_LIMBS;
        let moduli = P::moduli();
        let bs = P::base_powers();
        let bs_sqrd = P::double_base_powers();

        // The equation of this custom gate is (with sign s = ±1):
        // x * (1 + s * w) = y + z    (mod m)
        //
        // It models the coordinates of the complete addition formula
        // on twisted Edwards curves:
        // (Rx,Ry) = (Px,Py) + (Qx,Qy)
        // <=>
        // Rx * (1 + d * Px * Py * Qx * Qy) = Px * Qy +     Py * Qx
        // Ry * (1 - d * Px * Py * Qx * Qy) = Py * Qy - a * Px * Qx
        //
        //
        // Let x := 1 + sum_i B^i * x_i
        //     y := 1 + sum_i B^i * y_i
        //     z := 1 + sum_i B^i * z_i
        //     w := 1 + sum_i B^i * w_i
        //
        // Let m denote the foreign modulus. Define:
        //      sum_x := sum_i (B^i % m) * x_i
        //      sum_y := sum_i (B^i % m) * y_i
        //      sum_z := sum_i (B^i % m) * z_i
        //      sum_w := sum_i (B^i % m) * w_i
        //      sum_xw := sum_i sum_j (B^{i+j} % m) * x_i * w_j
        //
        // Equation x * (1 + s * w) = y + z (mod m), after expanding and rearranging can
        // be expressed as:
        //
        // (1 + s) * sum_x + s * (sum_w + sum_xw) - sum_y - sum_z + (s-1) = k * m
        // <=>
        // LHS = k * m   (over the integers)
        //
        // This equation over the integers can be enforced modulo the native modulus p
        // with the following constraints:
        //
        // LHS = (u + k_min) * m   (mod p),
        // LHS = u * (m % mj) + (k_min * m) % mj + (vj + lj_min) * mj   (mod p), ∀.mj

        let limbs_max = vec![&base - BI::one(); nb_limbs as usize];
        let limbs_max_sqrd_val = (&base - BI::one()).pow(2);
        let limbs_max_sqrd = vec![limbs_max_sqrd_val.clone(); (nb_limbs * nb_limbs) as usize];

        let max_sum = sum_bigints(&bs, &limbs_max);
        let max_sum_sqrd = sum_bigints(&bs_sqrd, &limbs_max_sqrd);

        // Abuse notation and let S := max_sum and S² := max_sum_sqrd:
        //
        // We can bound the LHS as follows:
        // If s = +1, LHS is in the range [-(2 * S),           3 * S + S²]
        // If s = -1, LHS is in the range [-(3 * S + S² + 2),         - 2]
        //
        // Union range:                   [-(3 * S + S² + 2),  3 * S + S²]
        let expr_min = -(BI::from(3) * &max_sum + &max_sum_sqrd + BI::from(2));
        let expr_max = BI::from(3) * &max_sum + &max_sum_sqrd;
        let expr_bounds = (expr_min, expr_max);

        let expr_mj_bounds: Vec<_> = moduli
            .iter()
            .map(|mj| {
                let bs_mj = bs.iter().map(|b| b.rem(mj)).collect::<Vec<_>>();
                let bs_sqrd_mj = bs_sqrd.iter().map(|b| b.rem(mj)).collect::<Vec<_>>();

                let max_sum_mj = sum_bigints(&bs_mj, &limbs_max);
                let max_sum_sqrd_mj = sum_bigints(&bs_sqrd_mj, &limbs_max_sqrd);

                let expr_min_mj = -(BI::from(3) * &max_sum_mj + &max_sum_sqrd_mj + BI::from(2));
                let expr_max_mj = BI::from(3) * &max_sum_mj + &max_sum_sqrd_mj;
                (expr_min_mj, expr_max_mj)
            })
            .collect();

        get_identity_auxiliary_bounds::<F, C::Base>(
            "addition",
            &moduli,
            expr_bounds,
            &expr_mj_bounds,
            nb_parallel_range_checks,
            max_bit_len,
        )
    }

    /// Configures the custom gate.
    pub fn configure<F, P>(
        meta: &mut ConstraintSystem<F>,
        field_chip_config: &FieldChipConfig,
        sign_col: Column<Fixed>,
        nb_parallel_range_checks: usize,
        max_bit_len: u32,
    ) -> AdditionConfig<C>
    where
        F: CircuitField,
        P: FieldEmulationParams<F, C::Base>,
    {
        let m = &C::Base::modulus().to_bigint().unwrap();
        let moduli = P::moduli();
        let bs = P::base_powers();
        let bs_sqrd = P::double_base_powers();

        let ((k_min, u_max), vs_bounds) =
            Self::bounds::<F, P>(nb_parallel_range_checks, max_bit_len);

        let q = meta.selector();

        // The layout is in three rows:
        // | x_0 ... x_k | w_0    ... w_k |
        // | y_0 ... y_k |                |  <-- selector enabled here (`sign` too)
        // | z_0 ... z_k | u v_0  ... v_l |

        meta.create_gate("Foreign-Edwards addition", |meta| {
            let x_limbs = get_advice_vec(meta, &field_chip_config.x_cols, Rotation::prev());
            let y_limbs = get_advice_vec(meta, &field_chip_config.x_cols, Rotation::cur());
            let z_limbs = get_advice_vec(meta, &field_chip_config.x_cols, Rotation::next());
            let w_limbs = get_advice_vec(meta, &field_chip_config.z_cols, Rotation::prev());
            let u = meta.query_advice(field_chip_config.u_col, Rotation::next());
            let vs = get_advice_vec(meta, &field_chip_config.v_cols, Rotation::next());
            let s = meta.query_fixed(sign_col, Rotation::cur());

            let xw_limbs = pair_wise_prod(&x_limbs, &w_limbs);

            // (1 + s) * sum_x + s * (sum_w + sum_xw) - sum_y - sum_z + (s-1)
            //  = (u + k_min) * m
            let native_id = (Expression::from(1) + s.clone()) * sum_exprs::<F>(&bs, &x_limbs)
                + s.clone() * (sum_exprs::<F>(&bs, &w_limbs) + sum_exprs::<F>(&bs_sqrd, &xw_limbs))
                - sum_exprs::<F>(&bs, &y_limbs)
                - sum_exprs::<F>(&bs, &z_limbs)
                + s.clone()
                - Expression::from(1)
                - (&u + Expression::Constant(bigint_to_fe::<F>(&k_min)))
                    * Expression::Constant(bigint_to_fe::<F>(m));

            let mut moduli_ids = moduli
                .iter()
                .zip(vs)
                .zip(vs_bounds.iter())
                .map(|((mj, vj), vj_bounds)| {
                    let bs_mj = bs.iter().map(|b| b.rem(mj)).collect::<Vec<_>>();
                    let bs_sqrd_mj = bs_sqrd.iter().map(|b| b.rem(mj)).collect::<Vec<_>>();
                    let (lj_min, _) = vj_bounds;

                    let xw_limbs_mj = pair_wise_prod(&x_limbs, &w_limbs);

                    (Expression::from(1) + s.clone()) * sum_exprs::<F>(&bs_mj, &x_limbs)
                        + s.clone()
                            * (sum_exprs::<F>(&bs_mj, &w_limbs)
                                + sum_exprs::<F>(&bs_sqrd_mj, &xw_limbs_mj))
                        - sum_exprs::<F>(&bs_mj, &y_limbs)
                        - sum_exprs::<F>(&bs_mj, &z_limbs)
                        + s.clone()
                        - Expression::from(1)
                        - &u * Expression::Constant(bigint_to_fe::<F>(&urem(m, mj)))
                        - Expression::Constant(bigint_to_fe::<F>(&urem(&(&k_min * m), mj)))
                        - (vj + Expression::Constant(bigint_to_fe::<F>(lj_min)))
                            * Expression::Constant(bigint_to_fe::<F>(mj))
                })
                .collect::<Vec<_>>();

            moduli_ids.push(native_id);

            Constraints::with_selector(q, moduli_ids)
        });

        AdditionConfig {
            q,
            sign_col,
            u_bounds: (k_min, u_max),
            vs_bounds,
            _marker: PhantomData,
        }
    }
}

/// Asserts the addition identity `x * (1 ± w) = y + z (mod m)`.
///
/// When `negate_w` is `false`, asserts `x * (1 + w) = y + z`.
/// When `negate_w` is `true`,  asserts `x * (1 - w) = y + z`.
//
// This is a gate for Edwards point addition. The same identity is invoked
// twice per addition: once for the x-coordinate and once for the
// y-coordinate of the result, with different assignments to `x, y, z, w`.
//
// This identity models both coordinates of the complete addition formula on
// twisted Edwards curves:
// `(Rx,Ry) = (Px,Py) + (Qx,Qy)`
// `<=>`
// `Rx * (1 + d * Px * Py * Qx * Qy) = Px * Qy + Py * Qx`
// and
// `Ry * (1 - d * Px * Py * Qx * Qy) = Py * Qy - a * Px * Qx`.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn assert_addition_coordinate<F, C, P, N>(
    layouter: &mut impl Layouter<F>,
    x: &AssignedField<F, C::Base, P>,
    y: &AssignedField<F, C::Base, P>,
    z: &AssignedField<F, C::Base, P>,
    w: &AssignedField<F, C::Base, P>,
    negate_w: bool,
    base_chip: &FieldChip<F, C::Base, P, N>,
    addition_config: &AdditionConfig<C>,
) -> Result<(), Error>
where
    F: CircuitField,
    C: CircuitCurve,
    P: FieldEmulationParams<F, C::Base>,
    N: NativeInstructions<F>,
{ unreachable!() 























































































































































}
