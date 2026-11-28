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

//! A module for in-circuit partial MSMs and its off-circuit analog.
//! These MSM have a fixed-base part which is represented by the corresponding
//! scalars only.
//! (The bases are assumed to be fixed and globally known.)

use std::collections::{btree_map::Entry, BTreeMap};

use ff::Field;
use midnight_curves::msm::msm_best;
use midnight_proofs::{
    circuit::{Layouter, Value},
    plonk::Error,
};

use crate::{
    field::AssignedNative,
    instructions::PublicInputInstructions,
    types::{InnerValue, Instantiable},
    verifier::{
        types::SelfEmulation,
        utils::{
            add_bounded_scalars, assign_bounded_scalars, mul_bounded_scalars, AssignedBoundedScalar,
        },
    },
};

/// Type for off-circuit multi-scalar multiplications.
///
/// This structure represents the following computation:
/// `<scalars, bases> + <fixed_bases, fixed_base_scalars>`
///
/// Note that the `fixed_bases` are not part of this structure, they are
/// supposed to be globally known and will be provided when evaluating the MSM.
///
/// (`scalars` and `bases` are guaranteed to have the same length.)
#[derive(Clone, Debug)]
pub struct Msm<S: SelfEmulation> {
    bases: Vec<S::C>,
    scalars: Vec<S::F>,
    fixed_base_scalars: BTreeMap<String, S::F>,
}

/// Type for in-circuit multi-scalar multiplications.
///
/// This is the in-circuit analog of `Msm<C>`.
#[derive(Clone, Debug)]
pub struct AssignedMsm<S: SelfEmulation> {
    bases: Vec<S::AssignedPoint>,
    pub(crate) scalars: Vec<AssignedBoundedScalar<S::F>>,
    fixed_base_scalars: BTreeMap<String, AssignedBoundedScalar<S::F>>,
}

impl<S: SelfEmulation> PartialEq for AssignedMsm<S> {
    fn eq(&self, other: &Self) -> bool { unreachable!() 



}
}

impl<S: SelfEmulation> Eq for AssignedMsm<S> {}

impl<S: SelfEmulation> Msm<S> {
    /// Creates a new MSM from the given slice of bases, scalars and a BTreeMap
    /// of fixed_base_scalars.
    ///
    /// # Panics
    ///
    /// If `|bases| != |scalars|`.
    pub fn new(
        bases: &[S::C],
        scalars: &[S::F],
        fixed_base_scalars: &BTreeMap<String, S::F>,
    ) -> Self { unreachable!() 






}

    /// The bases of this MSM.
    pub fn bases(&self) -> Vec<S::C> { unreachable!() 

}

    /// The (non-fixed-base) scalars of this MSM.
    pub fn scalars(&self) -> Vec<S::F> { unreachable!() 

}

    /// The fixed-base scalars of this MSM.
    pub fn fixed_base_scalars(&self) -> BTreeMap<String, S::F> { unreachable!() 

}

    /// Creates a new MSM from the given base-scalar pairs, with an empty tree
    /// of fixed_base_scalars.
    ///
    /// # Panics
    ///
    /// If `|bases| != |scalars|`.
    pub fn from_terms(bases: &[S::C], scalars: &[S::F]) -> Self { unreachable!() 






}

    /// Evaluates the variable part of the AssignedMsm (the scalar-base pairs)
    /// collapsing it to a single point (and a scalar of 1), leaving the
    /// fixed-base part intact.
    ///
    /// This function mutates self.
    pub fn collapse(&mut self) { unreachable!() 





}

    /// Given the actual fixed bases, resolves the fixed-base part of the MSM
    /// by pairing each named scalar with its base and moving them to regular
    /// variable-base entries.
    ///
    /// After this call, `fixed_base_scalars` becomes empty.
    ///
    /// # Panics
    ///
    /// If some of the keys in `fixed_base_scalars` do not appear in the
    /// provided `fixed_bases` map.
    pub fn resolve_fixed_bases(&mut self, fixed_bases: &BTreeMap<String, S::C>) { unreachable!() 






}

    /// Evaluates the MSM with the provided fixed_bases.
    /// I.e. it computes `<scalars, bases> + <fixed_bases, fixed_base_scalars>`.
    ///
    /// # Panics
    ///
    /// If some of the keys in the `fixed_base_scalars` of the MSM do not appear
    /// in the tree of `fixed_bases`.
    ///
    /// Note that the converse is not a problem, i.e., the keys of `fixed_bases`
    /// can be a superset of the keys of `fixed_base_scalars`.
    pub fn eval(&self, fixed_bases: &BTreeMap<String, S::C>) -> S::C { unreachable!() 











}

    /// Accumulates two MSMs with the given scalar r.
    /// The resulting MSM evaluates (on any `fixed_bases`) to
    /// `self.eval(fixed_bases) + r * other.eval(fixed_bases)`.
    pub fn accumulate_with_r(&self, other: &Self, r: S::F) -> Self { unreachable!() 














}
}

impl<S: SelfEmulation> InnerValue for AssignedMsm<S> {
    type Element = Msm<S>;

    fn value(&self) -> Value<Self::Element> { unreachable!() 



















}
}

impl<S: SelfEmulation> Instantiable<S::F> for AssignedMsm<S> {
    fn as_public_input(msm: &Msm<S>) -> Vec<S::F> { unreachable!() 








}

    /// Always returns `None`: the flat encoding loses the structural metadata
    /// needed to rebuild the MSM, so it is not invertible.
    fn from_public_input(_fields: &[S::F]) -> Option<Msm<S>> { unreachable!() 

}
}

impl<S: SelfEmulation> AssignedMsm<S> {
    /// Converts the off-circuit MSM into two vectors of scalars. The first
    /// will be used as a normal instance, whereas the second will be plugged-in
    /// in as a committed instance.
    ///
    /// The committed instance part corresponds to the (fixed and non-fixed)
    /// scalars of the MSM.
    pub fn as_public_input_with_committed_scalars(msm: &Msm<S>) -> (Vec<S::F>, Vec<S::F>) { unreachable!() 










}
}

impl<S: SelfEmulation> AssignedMsm<S> {
    pub(crate) fn in_circuit_as_public_input(
        &self,
        layouter: &mut impl Layouter<S::F>,
        curve_chip: &S::CurveChip,
    ) -> Result<Vec<AssignedNative<S::F>>, Error> { unreachable!() 














}

    pub(crate) fn constrain_as_public_input(
        &self,
        layouter: &mut impl Layouter<S::F>,
        curve_chip: &S::CurveChip,
        scalar_chip: &S::ScalarChip,
    ) -> Result<(), Error> { unreachable!() 











}

    pub(crate) fn constrain_as_public_input_with_committed_scalars(
        &self,
        layouter: &mut impl Layouter<S::F>,
        curve_chip: &S::CurveChip,
        scalar_chip: &S::ScalarChip,
    ) -> Result<(), Error> { unreachable!() 













}
}

impl<S: SelfEmulation> AssignedMsm<S> {
    /// Witnesses an MSM computation of `len` bases/scalars and a `BTreeMap` of
    /// fixed_base_scalars indexed by the given `fixed_base_names`.
    ///
    /// # Warning
    ///
    /// The points of the MSM are not enforced to be part of the relevant prime
    /// order subgroup.
    ///
    /// # Panics
    ///
    /// If `msm_value` is known and its number of variable bases differs from
    /// `len`, or its number of fixed-base scalars differs from
    /// `fixed_base_names.len()`.
    pub fn assign(
        layouter: &mut impl Layouter<S::F>,
        curve_chip: &S::CurveChip,
        scalar_chip: &S::ScalarChip,
        len: usize,
        fixed_base_names: &[String],
        msm_value: Value<Msm<S>>,
    ) -> Result<Self, Error> { unreachable!() 
































}

    /// An empty AssignedMsm with no fixed base scalars, that evaluates to the
    /// identity point.
    pub fn empty() -> Self { unreachable!() 





}

    /// Creates a new MSM from the given base (with a scalar of 1).
    pub fn from_term(scalar: &AssignedBoundedScalar<S::F>, base: &S::AssignedPoint) -> Self { unreachable!() 





}

    /// Creates a new MSM from the given fixed base name (with a scalar of 1).
    pub fn from_fixed_term(scalar: &AssignedBoundedScalar<S::F>, base_name: &str) -> Self { unreachable!() 





}

    /// Adds a `(scalar, base)` term to the AssignedMsm.
    pub fn add_term(&mut self, scalar: &AssignedBoundedScalar<S::F>, base: &S::AssignedPoint) { unreachable!() 


}

    /// Adds two AssignedMsm.
    pub fn add_msm(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
        scalar_chip: &S::ScalarChip,
        other: &Self,
    ) -> Result<(), Error> { unreachable!() 















}

    /// Evaluates the variable part of the AssignedMsm (the scalar-base pairs)
    /// collapsing it to a single point (and a scalar of 1), leaving the
    /// fixed-base part intact.
    ///
    /// This function mutates self.
    pub fn collapse(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
        curve_chip: &S::CurveChip,
        scalar_chip: &S::ScalarChip,
    ) -> Result<(), Error> { unreachable!() 












}

    /// Whether the MSM is a single base-scalar pair with no fixed-base scalars
    /// left, as [`collapse`](Self::collapse) after
    /// [`resolve_fixed_bases`](Self::resolve_fixed_bases) leaves it.
    ///
    /// This is a check on the shape only: the value of the scalar is a witness
    /// and is not inspected.
    pub fn is_collapsed(&self) -> bool { unreachable!() 

}

    /// Given the actual fixed bases, resolves the fixed-base part of the MSM
    /// by pairing each named scalar with its base and moving them to regular
    /// variable-base entries.
    ///
    /// After this call, `fixed_base_scalars` becomes empty.
    ///
    /// # Panics
    ///
    /// If some of the keys in `fixed_base_scalars` do not appear in the
    /// provided `fixed_bases` map.
    pub fn resolve_fixed_bases(&mut self, fixed_bases: &BTreeMap<String, S::AssignedPoint>) { unreachable!() 








}

    /// Scales all the scalars of the AssignedMsm by the given factor r.
    ///
    /// This function mutates self.
    pub fn scale(
        &mut self,
        layouter: &mut impl Layouter<S::F>,
        scalar_chip: &S::ScalarChip,
        r: &AssignedBoundedScalar<S::F>,
    ) -> Result<(), Error> { unreachable!() 









}

    /// Accumulates two AssignedMSMs with the a given scalar r.
    /// The resulting AssignedMSMs evaluates (on `fixed_bases`) to
    /// `self.eval(fixed_bases) + r * other.eval(fixed_bases)`.
    pub fn accumulate_with_r(
        &self,
        layouter: &mut impl Layouter<S::F>,
        scalar_chip: &S::ScalarChip,
        other: &Self,
        r: &AssignedBoundedScalar<S::F>,
    ) -> Result<Self, Error> { unreachable!() 







}
}
