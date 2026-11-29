use midnight_proofs::plonk::Constraints;
use super::*;
use crate::base_operations::types::blake2b_word::AssignedBlake2bWord;
use crate::base_operations::types::byte::Byte;
use crate::base_operations::types::row::AssignedRow;
use crate::base_operations::types::AssignedNative;
use types::blake2b_word::Blake2bWord;

pub mod addition_mod_64;
pub mod negate;
pub mod xor;

pub mod generic_limb_rotation;
pub mod rotate_63;

















































































































































/// Creates a gate that constraints that a given 64-bit word decomposition is correct.
/// The equation that should hold is:
/// full_number - (sum [i=0..7] -> limbs[i] * (1 << (8*i)) ) == 0
pub(crate) fn create_limb_decomposition_gate<F: PrimeField>(
    meta: &mut ConstraintSystem<F>,
    q_decompose: Selector,
    full_number_u64: Column<Advice>,
    limbs: [Column<Advice>; 8],
) {
    meta.create_gate("decompose in 8 bit words", |meta| {
        let q_decompose = meta.query_selector(q_decompose);
        let full_number = meta.query_advice(full_number_u64, Rotation::cur());
        let limbs: Vec<Expression<F>> =
            limbs.iter().map(|column| meta.query_advice(*column, Rotation::cur())).collect();
        let constraints = vec![
            q_decompose
                * (full_number
                    - limbs[0].clone()
                    - limbs[1].clone() * Expression::Constant(F::from(1 << 8))
                    - limbs[2].clone() * Expression::Constant(F::from(1 << 16))
                    - limbs[3].clone() * Expression::Constant(F::from(1 << 24))
                    - limbs[4].clone() * Expression::Constant(F::from(1 << 32))
                    - limbs[5].clone() * Expression::Constant(F::from(1 << 40))
                    - limbs[6].clone() * Expression::Constant(F::from(1 << 48))
                    - limbs[7].clone() * Expression::Constant(F::from(1 << 56))),
        ];
        Constraints::without_selector(constraints)
    })
}

/// Creates the necessary lookups to constrain that all the limbs in a given row are in the
/// range [0, 255].
pub(crate) fn create_range_check_gate<F: PrimeField>(
    meta: &mut ConstraintSystem<F>,
    t_range: TableColumn,
    q_range: Selector,
    limbs: [Column<Advice>; 8],
) {
    for limb in limbs {
        range_check_for_limb(meta, &limb, &q_range, &t_range);
    }
}

/// Creates the lookup of an 8-bit limb. It uses the [t-range] table, which is filled in the
/// [populate_lookup_table()] method, and the [q_range], which is turned on whenever needed
fn range_check_for_limb<F: PrimeField>(
    meta: &mut ConstraintSystem<F>,
    limb: &Column<Advice>,
    q_range: &Selector,
    t_range: &TableColumn,
) {
    meta.lookup(format!("lookup limb {limb:?}"), |meta| {
        let limb: Expression<F> = meta.query_advice(*limb, Rotation::cur());
        let q_range = meta.query_selector(*q_range);
        vec![(q_range * limb, *t_range)]
    });
}

/// Fills the [t_range] table with values in the range [0,255]
pub(crate) fn populate_lookup_table<F: PrimeField>(
    layouter: &mut impl Layouter<F>,
    t_range: TableColumn,
) -> Result<(), Error> {
    const LIMB_SIZE_IN_BITS: usize = 8;
    layouter.assign_table(
        || format!("range {LIMB_SIZE_IN_BITS}-bit check table"),
        |mut table| {
            for i in 0..1 << LIMB_SIZE_IN_BITS {
                table.assign_cell(|| "value", t_range, i, || Value::known(F::from(i as u64)))?;
            }
            Ok(())
        },
    )
}
