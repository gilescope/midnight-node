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

//! Map to curve in-circuit implementations.

use ff::Field;
use midnight_proofs::{circuit::Layouter, plonk::Error};

use super::{
    mtc_cpu::MapToCurveCPU,
    mtc_params::{MapToEdwardsParams, MapToWeierstrassParams},
};
use crate::{
    ecc::{
        curves::{CircuitCurve, EdwardsCurve},
        native::{AssignedNativePoint, EccChip},
    },
    instructions::{
        BinaryInstructions, DecompositionInstructions, EccInstructions, EqualityInstructions,
        FieldInstructions,
    },
    types::{AssignedBit, InnerConstants, InnerValue, Instantiable},
    CircuitField,
};

/// The set of in-circuit instructions for map-to-curve.
pub trait MapToCurveInstructions<F, C>: EccInstructions<F, C>
where
    F: CircuitField,
    C: CircuitCurve + MapToCurveCPU<C>,
{
    /// Map an element of the base field (a coordinate) to a pair of coordinates
    /// that satisfy the underlying curve equation.
    fn map_to_curve(
        &self,
        layouter: &mut impl Layouter<F>,
        u: &Self::Coordinate,
    ) -> Result<Self::Point, Error>;
}

impl<C> MapToCurveInstructions<C::Base, C> for EccChip<C>
where
    C: EdwardsCurve + MapToCurveCPU<C> + MapToEdwardsParams<C::Base>,
{
    fn map_to_curve(
        &self,
        layouter: &mut impl Layouter<C::Base>,
        u: &Self::Coordinate,
    ) -> Result<AssignedNativePoint<C>, Error> { unreachable!() 
























}
}

/// Map an element of the base field (a coordinate) to a pair of coordinates
/// that satisfy the underlying Weierstrass equation.
fn svdw_map_to_weierstrass<F, C, T>(
    layouter: &mut impl Layouter<F>,
    base_field: &impl DecompositionInstructions<F, T>,
    bool_chip: &(impl BinaryInstructions<F> + EqualityInstructions<F, AssignedBit<F>>),
    u: &T,
) -> Result<(T, T), Error>
where
    F: CircuitField,
    C: CircuitCurve + MapToWeierstrassParams<C::Base>,
    T: InnerValue<Element = C::Base> + Instantiable<F> + InnerConstants + Clone,
{ unreachable!() 

































































































}

/// Maps a pair of Weierstrass coordinates into Montgomery form.
fn weierstrass_to_montgomery<F, C, T>(
    layouter: &mut impl Layouter<F>,
    base_field: &impl FieldInstructions<F, T>,
    x: &T,
    y: &T,
) -> Result<(T, T), Error>
where
    F: CircuitField,
    C: CircuitCurve + MapToEdwardsParams<C::Base>,
    T: InnerValue<Element = C::Base> + Instantiable<F> + InnerConstants + Clone,
{ unreachable!() 












}

/// Maps a pair of coordinates in Montgomery form into Edwards coordinates.
fn montgomery_to_edwards<F, C, T>(
    layouter: &mut impl Layouter<F>,
    base_field: &impl FieldInstructions<F, T>,
    x: &T,
    y: &T,
) -> Result<(T, T), Error>
where
    F: CircuitField,
    C: CircuitCurve + MapToEdwardsParams<C::Base>,
    T: InnerValue<Element = C::Base> + Instantiable<F> + InnerConstants + Clone,
{ unreachable!() 























}
