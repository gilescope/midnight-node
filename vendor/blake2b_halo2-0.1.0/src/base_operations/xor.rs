use super::*;
use crate::base_operations::types::blake2b_word::AssignedBlake2bWord;
use crate::base_operations::types::byte::Byte;
use crate::base_operations::types::row::AssignedRow;

/// This config handles the xor operation in the trace. Requires a representation in 8-bit limbs
/// because it uses a lookup table like this one:
///
/// | lhs | rhs | lhs xor rhs |
/// |  0  |  0  |      0      |
/// |  0  |  1  |      1      |
/// ...
/// | 255 | 255 |      0      |
///
/// The table has 2^8 * 2^8 = 2^16 rows, since we need to check all the possible
/// combinations of 8-bit numbers.
/// Then, with the help of the Decompose8Config, the final representation in the trace will be:
///
/// | full_number_lhs    | limb_0_lhs    | limb_1_lhs    | ... | limb_7_lhs    |
/// | full_number_rhs    | limb_0_rhs    | limb_1_rhs    | ... | limb_7_rhs    |
/// | full_number_result | limb_0_result | limb_1_result | ... | limb_7_result |
#[derive(Clone, Debug)]
pub(crate) struct XorConfig {
    /// Lookup table columns
    t_xor_left: TableColumn,
    t_xor_right: TableColumn,
    t_xor_out: TableColumn,

    /// Selector for the xor gate
    pub q_xor: Selector,

    /// Involved columns
    full_number_u64: Column<Advice>,
    limbs: [Column<Advice>; 8],

    /// Selector for the decomposition
    q_decompose: Selector,
}

impl XorConfig {
    /// Method that populates the lookup table. Must be called only once in the user circuit.
    pub(crate) fn populate_xor_lookup_table<F: PrimeField>(
        &self,
        layouter: &mut impl Layouter<F>,
    ) -> Result<(), Error> {
        layouter.assign_table(
            || "xor check table",
            |mut table| {
                for left in 0..256 {
                    for right in 0..256 {
                        let index = left * 256 + right;
                        let result = left ^ right;
                        table.assign_cell(
                            || "left_value",
                            self.t_xor_left,
                            index,
                            || Value::known(F::from(left as u64)),
                        )?;
                        table.assign_cell(
                            || "right_value",
                            self.t_xor_right,
                            index,
                            || Value::known(F::from(right as u64)),
                        )?;
                        table.assign_cell(
                            || "out_value",
                            self.t_xor_out,
                            index,
                            || Value::known(F::from(result as u64)),
                        )?;
                    }
                }
                Ok(())
            },
        )?;
        Ok(())
    }

    /// This method generates the xor rows in the trace. Copying both operands into new rows on the
    /// trace and then performing the xor operation on the row limbs. Each limb of the result is
    /// looked up in a table to check that it is the xor result of the corresponding limbs of the
    /// operands
    pub(crate) fn generate_xor_rows_from_cells<F: PrimeField>(
        &self,
        region: &mut Region<'_, F>,
        offset: &mut usize,
        lhs: &AssignedBlake2bWord<F>,
        rhs: &AssignedBlake2bWord<F>,
    ) -> Result<AssignedRow<F>, Error> { unreachable!() 















}

    /// This is similar to generate_xor_rows_from_cells but it reuses the first operand of the
    /// operation Note that this method will work only if first_operand_row is the immediate
    /// previous row in the trace.
    pub(crate) fn generate_xor_rows_reusing_first_operand<F: PrimeField>(
        &self,
        region: &mut Region<'_, F>,
        offset: &mut usize,
        first_operand_row: &AssignedRow<F>,
        second_operand: &AssignedBlake2bWord<F>,
    ) -> Result<AssignedRow<F>, Error> { unreachable!() 















}

    /// This method uses [create_row_with_word_and_limbs] which is a method that doesn't range
    /// check the limbs. This is on purpose, because those limbs will be range-checked by this
    /// gate when doing the lookups.
    fn generate_xor_result_row<F: PrimeField>(
        &self,
        region: &mut Region<'_, F>,
        offset: &mut usize,
        first_operand_row: &AssignedRow<F>,
        second_operand_row: &AssignedRow<F>,
    ) -> Result<AssignedRow<F>, Error> { unreachable!() 

























}

    pub(crate) fn configure<F: PrimeField>(
        meta: &mut ConstraintSystem<F>,
        limbs_8_bits: [Column<Advice>; 8],
        full_number_u64: Column<Advice>,
        limbs: [Column<Advice>; 8],
        q_decompose: Selector,
    ) -> Self {
        let q_xor = meta.complex_selector();
        let t_xor_left = meta.lookup_table_column();
        let t_xor_right = meta.lookup_table_column();
        let t_xor_out = meta.lookup_table_column();

        // We need to perform a lookup for each limb
        for limb in limbs_8_bits {
            meta.lookup(format!("xor lookup limb {limb:?}"), |meta| {
                let left: Expression<F> = meta.query_advice(limb, Rotation(0));
                let right: Expression<F> = meta.query_advice(limb, Rotation(1));
                let out: Expression<F> = meta.query_advice(limb, Rotation(2));
                let q_xor = meta.query_selector(q_xor);
                vec![
                    (q_xor.clone() * left, t_xor_left),
                    (q_xor.clone() * right, t_xor_right),
                    (q_xor.clone() * out, t_xor_out),
                ]
            });
        }

        Self {
            t_xor_left,
            t_xor_right,
            t_xor_out,
            q_xor,
            full_number_u64,
            limbs,
            q_decompose,
        }
    }
}
