use std::marker::PhantomData;

use crate::base_operations::addition_mod_64::AdditionMod64Config;
use crate::base_operations::generic_limb_rotation::LimbRotation;
use crate::base_operations::negate::NegateConfig;
use crate::base_operations::rotate_63::Rotate63Config;
use crate::types::blake2b_word::AssignedBlake2bWord;
use crate::types::byte::AssignedByte;
use crate::types::row::AssignedRow;
use crate::types::AssignedNative;
use crate::base_operations::xor::XorConfig;
use crate::base_operations::{
    create_limb_decomposition_gate, create_range_check_gate
,
};
use crate::blake2b::blake2b_instructions::{Blake2bInstructions, ConstantCells};
use crate::blake2b::utils::{
    compute_processed_bytes_count_value_for_iteration, constrain_padding_cells_to_equal_zero,
    enforce_input_sizes, full_number_of_each_state_row, get_total_blocks_count,
    zeros_to_pad_in_current_block, ABCD, BLAKE2B_BLOCK_SIZE, IV_CONSTANTS, SIGMA,
};
use crate::blake2b::NB_BLAKE2B_ADVICE_COLS;
use ff::{Field, PrimeField};
use midnight_proofs::circuit::{Chip, Layouter, Region};
use midnight_proofs::plonk::{Advice, Column, ConstraintSystem, Error, Fixed, Selector, TableColumn};

/// Selectors and columns for the blake2b chip implementation.
#[derive(Clone, Debug)]
pub struct Blake2bConfig {
    /// Base oprerations configs
    addition_config: AdditionMod64Config,
    generic_limb_rotation_config: LimbRotation,
    rotate_63_config: Rotate63Config,
    xor_config: XorConfig,
    negate_config: NegateConfig,
    /// Advice columns
    full_number_u64: Column<Advice>,
    /// Columns for the blake2b limbs.
    pub limbs: [Column<Advice>; 8],
    /// Decomposition selectors
    q_range: Selector,
    q_decompose: Selector,
    t_range: TableColumn,
}

/// This is the main chip for the Blake2b hash function. It is responsible for the entire hash computation.
/// It contains all the necessary chips and some extra columns.
///
/// This implementation uses addition with 8 limbs and computes xor with a table that precomputes
/// all the possible 8-bit operands. Since all operations have operands with 8-bit decompositions,
/// we can recycle some rows per iteration of the algorithm for every operation.
#[derive(Clone, Debug)]
pub struct Blake2bChip<F> {
    config: Blake2bConfig,
    _marker: PhantomData<F>,
}

impl<F: Field> Chip<F> for Blake2bChip<F> {
    type Config = Blake2bConfig;
    type Loaded = ();

    fn config(&self) -> &Self::Config { unreachable!() 

}

    fn loaded(&self) -> &Self::Loaded { unreachable!() 

}
}


impl<F: PrimeField> Blake2bChip<F> {
    /// Generation of a fresh circuit from a configuration.
    pub fn new(config: &Blake2bConfig) -> Self { unreachable!() 




}

    /// Configuration of the circuit, this includes initialization of all the necessary configs.
    /// It should be called in the configuration of the user circuit before instantiating the
    /// Blake2b gadget.
    ///
    /// Note: following the convention in midnight-circuits, this function enables equality on all
    /// necessary columns, i.e., it should not be done manually before calling this function.
    pub fn configure(
        meta: &mut ConstraintSystem<F>,
        constants: Column<Fixed>,
        full_number_u64: Column<Advice>,
        limbs: [Column<Advice>; NB_BLAKE2B_ADVICE_COLS - 1],
    ) -> <Self as Chip<F>>::Config {
        // Enabling column properties.
        meta.enable_constant(constants);
        meta.enable_equality(full_number_u64);
        for limb in limbs {
            meta.enable_equality(limb);
        }

        // Gate that checks if the 8-bit limb decomposition is correct
        let q_decompose = meta.complex_selector();
        create_limb_decomposition_gate(meta, q_decompose, full_number_u64, limbs);

        // Range-check lookups
        let q_range = meta.complex_selector();
        let t_range = meta.lookup_table_column();
        create_range_check_gate(meta, t_range, q_range, limbs);

        // Config that is the same for every optimization
        let rotate_63_config =
            Rotate63Config::configure(meta, full_number_u64, q_decompose, q_range);
        let negate_config = NegateConfig::configure(meta, full_number_u64);
        let generic_limb_rotation_config = LimbRotation::configure(q_decompose);

        // Config that is optimization-specific
        // For the carry column we'll reuse the first limb column for optimization reasons
        let addition_config =
            AdditionMod64Config::configure(meta, full_number_u64, limbs[0], q_decompose, q_range);
        let xor_config = XorConfig::configure(meta, limbs, full_number_u64, limbs, q_decompose);

        Blake2bConfig {
            addition_config,
            generic_limb_rotation_config,
            rotate_63_config,
            xor_config,
            negate_config,
            full_number_u64,
            limbs,
            q_range,
            q_decompose,
            t_range,
        }
    }

    /// Loading the tables used in the chip.
    pub fn load(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> { unreachable!() 

}
}

impl<F: PrimeField> Blake2bChip<F> {

    /// Bitwise negation operation. This is used only once in the circuit, at the beginning of the
    /// last compress iteration. It's implemented through a [NegateConfig] which establishes all the
    /// necessary restrictions.
    fn not(
        &self,
        input_cell: &AssignedBlake2bWord<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedBlake2bWord<F>, Error> { unreachable!() 






}

    /// Bitwise xor operation. It's performed over two assigned blake2b words. Is one of the most
    /// used operations in the Blake2b function and implemented through a [XorConfig] which
    /// creates all the necessary lookups.
    fn xor(
        &self,
        lhs: &AssignedBlake2bWord<F>,
        rhs: &AssignedBlake2bWord<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedRow<F>, Error> { unreachable!() 

}

    /// Addition operation. It's performed over two assigned blake2b words. Is one of the most
    /// used operations in the Blake2b function and implemented through a [AdditionMod64Config]
    /// which creates all the necessary lookups.
    fn add(
        &self,
        lhs: &AssignedBlake2bWord<F>,
        rhs: &AssignedBlake2bWord<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedRow<F>, Error> { unreachable!() 














}












}

impl<F: PrimeField> Blake2bChip<F> {
}
