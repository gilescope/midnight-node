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
    create_limb_decomposition_gate, create_range_check_gate, generate_row_from_assigned_bytes,
    populate_lookup_table,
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

impl<F: PrimeField> Blake2bInstructions<F> for Blake2bChip<F> {
    /// This optimization uses 2 tables:
    /// * A lookup table for range-checks of 8 bits: [0, 255]
    /// * A lookup table consisting of 3 columns that pre-computes the xor operation of 16 bits.
    fn populate_lookup_tables(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        self.populate_lookup_table_8(layouter)?;
        self.populate_xor_lookup_table(layouter)
    }

    /// Here the constants that will be used throughout the algorithm are assigned in some storage
    /// cells at the begining of the trace.
    fn assign_constant_advice_cells(
        &self,
        output_size: usize,
        key_size: usize,
        region: &mut Region<'_, F>,
        advice_offset: &mut usize,
    ) -> Result<ConstantCells<F>, Error> { unreachable!() 




























}

    /// The initial state is known at circuit building time because it depends on fixed constants,
    /// key size and output size.
    fn compute_initial_state(
        &self,
        iv_constant_cells: &[AssignedBlake2bWord<F>; 8],
        initial_state_0: AssignedBlake2bWord<F>,
    ) -> Result<[AssignedBlake2bWord<F>; 8], Error> { unreachable!() 



}

    #[allow(clippy::too_many_arguments)]
    fn perform_blake2b_iterations(
        &self,
        region: &mut Region<'_, F>,
        offset: &mut usize,
        input: &[AssignedNative<F>],
        key: &[AssignedNative<F>],
        iv_constants: &[AssignedBlake2bWord<F>; 8],
        global_state: &mut [AssignedBlake2bWord<F>; 8],
        zero_constant_cell: AssignedNative<F>,
    ) -> Result<[AssignedByte<F>; 64], Error> { unreachable!() 

































































}

    fn compress(
        &self,
        region: &mut Region<'_, F>,
        row_offset: &mut usize,
        iv_constants: &[AssignedBlake2bWord<F>; 8],
        global_state: &mut [AssignedBlake2bWord<F>; 8],
        current_block: [AssignedBlake2bWord<F>; 16],
        processed_bytes_count: u64,
        is_last_block: bool,
    ) -> Result<[AssignedByte<F>; 64], Error> { unreachable!() 

















































}

    fn mix(
        &self,
        state_indexes: [usize; 4],
        x: AssignedBlake2bWord<F>,
        y: AssignedBlake2bWord<F>,
        state: &mut [AssignedBlake2bWord<F>; 16],
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<(), Error> { unreachable!() 









































}
}

impl<F: PrimeField> Blake2bChip<F> {
    /// Generation of a fresh circuit from a configuration.
    pub fn new(config: &Blake2bConfig) -> Self {
        Self {
            config: config.clone(),
            _marker: PhantomData,
        }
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
    pub fn load(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        self.populate_lookup_tables(layouter)
    }
}

impl<F: PrimeField> Blake2bChip<F> {
    /// Blake2b uses a fixed initialization vector (iv). This method assigns those
    /// fixed values to advice cells. The cells used are the 8 limbs in the very first row of the
    /// trace. This is implementation specific.
    fn assign_iv_constants_to_fixed_cells(
        &self,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<[AssignedBlake2bWord<F>; 8], Error> { unreachable!() 












}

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

    /// Bitwise rotation mod 64 bits. 63 bits to the right. Internally uses a [Rotate63Config] and
    /// only receives the full number as input because it doesn't need the limbs to establish the
    /// necessary restrictions.
    fn rotate_right_63(
        &self,
        input: AssignedBlake2bWord<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedBlake2bWord<F>, Error> { unreachable!() 







}

    /// Bitwise rotation mod 64 bits. 16 bits to the right. Internally uses the [LimbRotation] gate
    /// and receives an [AssignedRow] as input because it needs the limbs to establish the
    /// necessary restrictions. It only returns the full number, not the resulting row.
    fn rotate_right_16(
        &self,
        input_row: AssignedRow<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedBlake2bWord<F>, Error> { unreachable!() 








}

    /// Bitwise rotation mod 64 bits. 24 bits to the right. Internally uses the [LimbRotation] gate
    /// and receives an [AssignedRow] as input because it needs the limbs to establish the
    /// necessary restrictions. It only returns the full number, not the resulting row.
    fn rotate_right_24(
        &self,
        input_row: AssignedRow<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedBlake2bWord<F>, Error> { unreachable!() 








}

    /// Bitwise rotation mod 64 bits. 32 bits to the right. Internally uses the [LimbRotation] gate
    /// and receives an [AssignedRow] as input because it needs the limbs to establish the
    /// necessary restrictions. It only returns the full number, not the resulting row.
    fn rotate_right_32(
        &self,
        input_row: AssignedRow<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedBlake2bWord<F>, Error> { unreachable!() 








}

    /// This method performs a regular [xor] operation with the difference that it returns the whole
    /// row in the trace, instead of just the cell holding the full value. This allows an optimization
    /// where the next operation (which is a rotation) can just read the limbs directly and apply
    /// the limb rotation without copying them.
    /// This method reuse the first operand of the operation, so it doesn't need to copy it.
    /// That's why it receives a [AssignedRow] as input, to let us reuse the limbs, which we need
    /// to perform the XOR operation
    fn xor_copying_one_parameter(
        &self,
        previous_operand: &AssignedRow<F>,
        cell_to_copy: &AssignedBlake2bWord<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedRow<F>, Error> { unreachable!() 






}

    /// This method behaves like [add], with the difference that it takes advantage of the fact that
    /// the last row in the circuit is one of the operands of the addition, so it only needs to copy
    /// one parameter because the other is already on the trace.
    fn add_copying_one_parameter(
        &self,
        previous_cell: &AssignedBlake2bWord<F>,
        cell_to_copy: &AssignedBlake2bWord<F>,
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedRow<F>, Error> { unreachable!() 













}

    /// Fills the 8-bit range-check lookup table
    fn populate_lookup_table_8(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        populate_lookup_table(layouter, self.config.t_range)
    }

    /// The xor lookup table is created by the [XorConfig], since it establishes the lookups over it.
    fn populate_xor_lookup_table(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        self.config.xor_config.populate_xor_lookup_table(layouter)
    }

    /// Given an array of [AssignedNative] byte-values, it puts in the circuit a full row with those
    /// bytes in the limbs and the resulting full number in the first column. The resulting values
    /// are range-checked by the circuit.
    fn new_row_from_assigned_bytes(
        &self,
        bytes: &[AssignedNative<F>; 8],
        region: &mut Region<'_, F>,
        offset: &mut usize,
    ) -> Result<AssignedRow<F>, Error> { unreachable!() 











}

    /// This method is used when building the block words from the input bytes. It receives a list
    /// of 128 [AssignedNative] bytes that still haven't been range-checked and returns a list of
    /// 16 [AssignedRow] putted in the trace, range-checked and ready for use in the algorithm.
    fn block_words_from_bytes(
        &self,
        region: &mut Region<'_, F>,
        offset: &mut usize,
        block: [AssignedNative<F>; 128],
    ) -> Result<[AssignedRow<F>; 16], Error> { unreachable!() 








}

    /// Computes the values of the current block in the blake2b algorithm, based on the input and
    /// the block number we're on, among other relevant data.
    #[allow(clippy::too_many_arguments)]
    fn build_values_for_current_block(
        input: &[AssignedNative<F>],
        key: &[AssignedNative<F>],
        block_number: usize,
        last_input_block_index: usize,
        is_key_empty: bool,
        is_last_block: bool,
        is_key_block: bool,
        zero_constant_cell: AssignedNative<F>,
    ) -> Vec<AssignedNative<F>> { unreachable!() 















}

    /// Assigns an u64 constant to trace[row_offset][limbs[limb_index]] cell.
    fn assign_limb_constant_u64(
        &self,
        region: &mut Region<'_, F>,
        row_offset: &usize,
        description: &str,
        constant: u64,
        limb_index: usize,
    ) -> Result<AssignedBlake2bWord<F>, Error> { unreachable!() 







}
}

impl<F: PrimeField> Blake2bChip<F> {
    /// Main method of the chip. The 'input' and 'key' cells should be filled with byte values.
    pub fn hash(
        &self,
        layouter: &mut impl Layouter<F>,
        input: &[AssignedNative<F>],
        key: &[AssignedNative<F>],
        output_size: usize,
    ) -> Result<[AssignedByte<F>; 64], Error> { unreachable!() 






























}
}
