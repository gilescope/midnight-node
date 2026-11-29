//! Basic types for the blake2b chip.

/// This module holds types that exist across our code to explicitly state that a value is in a
/// given range. Everytime you see an AssignedBit, AssignedByte, AssignedBlake2bWord or AssignedRow,
/// you can be certain that all their values were range checked (both in the synthesize and in the
/// circuit constraints).
///
/// All these types are created in a context where its value has been constrained by a circuit
/// restriction to be in range.
use ff::PrimeField;
use midnight_proofs::circuit::AssignedCell;
use num_bigint::BigUint;

/// Native type for an [AssignedCell] that hasn't been constrained yet
pub type AssignedNative<F> = AssignedCell<F, F>;

/// Module for assigned bits.
pub mod bit;
/// Module for assigned bytes.
pub mod byte;
/// Module for assigned blake2b words.
pub mod blake2b_word;
/// Module for assigned blake2b rows.
pub mod row;


















