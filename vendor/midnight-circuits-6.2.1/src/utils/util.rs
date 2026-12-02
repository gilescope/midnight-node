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
use num_traits::Num;
#[cfg(any(test, feature = "testing"))]
use {
    midnight_proofs::circuit::Layouter,
    midnight_proofs::plonk::{Column, ConstraintSystem, Instance},
};

pub fn modulus<F: PrimeField>() -> BigUint {
    BigUint::from_str_radix(&F::MODULUS[2..], 16).unwrap()
}

/// Returns a quadratic non-residue of the given field.
pub fn qnr<F: PrimeField>() -> F { unreachable!() 


}

pub fn big_to_fe<F: PrimeField>(e: BigUint) -> F { unreachable!() 



}

pub fn fe_to_big<F: PrimeField>(fe: F) -> BigUint { unreachable!() 

}

/// Panics if the conversion is not possible.
pub fn fe_to_u32<F: PrimeField>(fe: F) -> u32 { unreachable!() 



}

/// Panics if the conversion is not possible.
pub fn fe_to_u64<F: PrimeField>(fe: F) -> u64 { unreachable!() 



}









pub fn u32_to_fe<F: PrimeField>(x: u32) -> F { unreachable!() 

}

pub fn u64_to_fe<F: PrimeField>(x: u64) -> F { unreachable!() 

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
pub fn fe_to_le_bits<F: PrimeField>(value: &F, nb_bits: Option<usize>) -> Vec<bool> { unreachable!() 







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
