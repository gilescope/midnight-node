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

// TODO: We should add docs to all of this utilities.
#![allow(missing_docs)]

use ff::PrimeField;
#[cfg(any(test, feature = "testing"))]
use midnight_proofs::plonk::Error;
use num_bigint::{BigInt as BI, BigUint, Sign};
use num_integer::Integer;
use num_traits::{Num, One, Signed, Zero};
#[cfg(any(test, feature = "testing"))]
use {
    midnight_proofs::circuit::Layouter,
    midnight_proofs::plonk::{Column, ConstraintSystem, Instance},
};

pub fn modulus<F: PrimeField>() -> BigUint {
    BigUint::from_str_radix(&F::MODULUS[2..], 16).unwrap()
}

/// Returns a quadratic non-residue of the given field.
pub fn qnr<F: PrimeField>() -> F {
    debug_assert!(bool::from(F::MULTIPLICATIVE_GENERATOR.sqrt().is_none()));
    F::MULTIPLICATIVE_GENERATOR
}

pub fn big_to_fe<F: PrimeField>(e: BigUint) -> F {
    let modulus = modulus::<F>();
    let e = e % modulus;
    F::from_str_vartime(&e.to_str_radix(10)[..]).unwrap()
}

pub fn fe_to_big<F: PrimeField>(fe: F) -> BigUint {
    BigUint::from_bytes_le(fe.to_repr().as_ref())
}

/// Panics if the conversion is not possible.
pub fn fe_to_u32<F: PrimeField>(fe: F) -> u32 {
    let u32_digits = fe_to_big(fe).to_u32_digits();
    assert!(u32_digits.len() <= 1);
    u32_digits.first().cloned().unwrap_or(0)
}

/// Panics if the conversion is not possible.
pub fn fe_to_u64<F: PrimeField>(fe: F) -> u64 {
    let u64_digits = fe_to_big(fe).to_u64_digits();
    assert!(u64_digits.len() <= 1);
    u64_digits.first().cloned().unwrap_or(0)
}

/// Panics if the conversion is not possible.
pub fn fe_to_u128<F: PrimeField>(fe: F) -> u128 { unreachable!() 




}

pub fn u32_to_fe<F: PrimeField>(x: u32) -> F {
    F::from(x as u64)
}

pub fn u64_to_fe<F: PrimeField>(x: u64) -> F {
    F::from(x)
}

pub fn u128_to_fe<F: PrimeField>(x: u128) -> F {
    F::from_u128(x)
}

fn from_u64_le_digits<F: PrimeField>(digits: &[u64]) -> F {
    if digits.is_empty() {
        return F::ZERO;
    }

    let mut acc = F::from(*digits.last().unwrap());
    for digit in digits.iter().rev().skip(1) {
        for _ in 0..64 {
            acc = acc.double();
        }
        acc += F::from(*digit)
    }
    acc
}

pub fn bigint_to_fe<F: PrimeField>(value: &BI) -> F where
{
    let (sign, u64_chunks) = value.to_u64_digits();
    let res = from_u64_le_digits::<F>(&u64_chunks);

    if sign == Sign::Minus {
        -res
    } else {
        res
    }
}

pub fn fe_to_bigint<F: PrimeField>(value: &F) -> BI {
    BI::from_bytes_le(Sign::Plus, F::to_repr(value).as_ref())
}

/// Decompose the given field element into little-endian bits.
///
/// - If `nb_bits = None`, the output will have as many bits as necessary to
///   represent the given element, but no more.
/// - If `nb_bits` is provided, the output will have the specified length,
///   possibly with trailing zeros.
///
/// # Panics
///
/// If `value` does not fit in `nb_bits` bits when such argument is provided.
pub fn fe_to_le_bits<F: PrimeField>(value: &F, nb_bits: Option<usize>) -> Vec<bool> {
    let big = fe_to_big(*value);
    let mut bits: Vec<bool> = (0..big.bits()).map(|i| big.bit(i)).collect();
    if let Some(n) = nb_bits {
        assert!(n >= bits.len());
        bits.resize(n, false);
    }
    bits
}

/// The field element represented by an L-bit little-endian bitstring.
///
/// # Panics
///
/// If `|bits| > F::NUM_BITS`.
pub fn le_bits_to_field_elem<F: PrimeField>(bits: &[bool]) -> F { unreachable!() 















}

/// Off-circuit GLV scalar decomposition.
/// Given a scalar `x`, and the cubic-root `zeta`, returns `(s1, x1), (s2, x2)`
/// with x = ±x1 + zeta * (±x2), where the sign in front of `x1`
/// (resp. `x2`) depends on `s1` (resp. `s2`) as `+ if s1 else -`.
///
/// The resulting `x1` and `x2` are half-size, i.e. they can be expressed
/// with at most `ceil(F::NUM_BITS / 2)` bits.
pub fn glv_scalar_decomposition<F: PrimeField>(x: &F, zeta: &F) -> ((bool, F), (bool, F)) { unreachable!() 














































































}

/// A trait for configuring and instantiating chips in a simple way, without
/// sharing resources with other chips.
/// Only call `load_from_scratch` on chips/gadgets that were created with
/// `new_from_scratch`.
#[cfg(any(test, feature = "testing"))]
pub trait FromScratch<F: PrimeField> {
    type Config: Clone + std::fmt::Debug;

    fn new_from_scratch(config: &Self::Config) -> Self;

    fn configure_from_scratch(
        meta: &mut ConstraintSystem<F>,
        instance_columns: &[Column<Instance>; 2],
    ) -> Self::Config;

    fn load_from_scratch(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error>;
}
