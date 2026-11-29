use midnight_proofs::plonk::Constraints;
use super::*;
use crate::base_operations::types::bit::AssignedBit;
use crate::base_operations::types::blake2b_word::{AssignedBlake2bWord, Blake2bWord};
use crate::base_operations::types::row::AssignedRow;

/// Config used to constrain addition mod 64-bits. It generates
/// a decomposed result in limbs, which will be used in one of the optimizations.
#[derive(Clone, Debug)]
pub(crate) struct AdditionMod64Config {
    carry: Column<Advice>,
    pub(crate) q_add: Selector,
    q_decompose: Selector,
    q_range: Selector,
}

impl AdditionMod64Config {
    /// Creates the necessary gate for the operation to be constrained
    /// The gate that will be used to check the sum of two numbers mod 2^64
    /// The gate is defined as:
    ///     sum mod 2 ^ 64 = full_number_result - full_number_x - full_number_y
    ///                     + carry * (1 << 64)
    ///    carry = carry * (1 - carry)
    ///
    /// Note that the full number is range checked to be a 64-bit number because we
    /// are using 8-bit limbs and the q_decompose and q_range selectors below.
    pub(crate) fn configure<F: PrimeField>(
        meta: &mut ConstraintSystem<F>,
        full_number_u64: Column<Advice>,
        carry: Column<Advice>,
        q_decompose: Selector,
        q_range: Selector,
    ) -> Self {
        let q_add = meta.complex_selector();

        meta.create_gate("sum mod 2 ^ 64", |meta| {
            let q_add = meta.query_selector(q_add);
            let full_number_x = meta.query_advice(full_number_u64, Rotation(0));
            let full_number_y = meta.query_advice(full_number_u64, Rotation(1));
            let full_number_result = meta.query_advice(full_number_u64, Rotation(2));
            let carry = meta.query_advice(carry, Rotation(1));

            let constraints = vec![
                q_add.clone()
                    * (full_number_result - full_number_x - full_number_y
                        + carry.clone() * (Expression::Constant(F::from_u128(1u128 << 64)))),
                q_add * carry.clone() * (Expression::Constant(F::from_u128(1u128)) - carry),
            ];

            Constraints::without_selector(constraints)
        });

        Self {
            carry,
            q_add,
            q_decompose,
            q_range,
        }
    }

    


























































    












    



    



}
