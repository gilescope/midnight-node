use std::marker::PhantomData;

use ff::PrimeField;
use midnight_proofs::{
    circuit::{AssignedCell, Chip, Layouter, Value},
    plonk::Error,
};

use crate::{
    constants::KECCAK_ABSORB_BYTES, instructions::Keccackf1600Instructions, packed_chip::PackedChip,
};

#[derive(Debug, Clone, Copy)]
/// Enum that represents the two supported hash modes. These are:
///
/// - the Sha3_256 hash as standardized by NIST,
/// - the Keccak256 hash as submitted by the Keccak team and used by Ethereum.
///
/// These only differ slightly in the implementation of message-padding.
///
/// The two corresponding references can be found in
///
/// - [FIPS PUB 202](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.202.pdf)
/// - [The Keccak reference](https://keccak.team/files/Keccak-reference-3.0.pdf)
enum HashMode {
    Sha3_256,
    Keccak256,
}

/// A gadget that computs a SHA3 digest in either Sha3_256 or Keccak256 mode.
#[derive(Debug)]
struct Sha3Family<F, KeccakF>
where
    F: PrimeField,
    KeccakF: Keccackf1600Instructions<F>,
{
    chip: KeccakF,
    mode: HashMode,
    phantom: PhantomData<F>,
}

impl<F, KeccakF> Sha3Family<F, KeccakF>
where
    F: PrimeField,
    KeccakF: Keccackf1600Instructions<F>,
{
    /// Helper function that takes as input the assigned padding bytes
    /// and constraints the padding bytes to have the right (constant) value.
    fn constrain_padding(
        &self,
        layouter: &mut impl Layouter<F>,
        assigned_padding_bytes: &[KeccakF::AssignedByte],
    ) -> Result<(), Error> { unreachable!() 











































}

    fn new(chip: KeccakF, mode: HashMode) -> Self { unreachable!() 





}

    /// Digests the `hash_input` in circuit and returns the assigned output.
    fn digest(
        &self,
        layouter: &mut impl Layouter<F>,
        hash_input: &[Value<u8>],
    ) -> Result<(Vec<KeccakF::AssignedByte>, KeccakF::Digest), Error> { unreachable!() 



































































}
}

/// A wrapper gadget that computs a SHA3_256 digest.
#[derive(Debug, Clone)]
pub struct Sha3_256<F, KeccakF>
where
    F: PrimeField,
    KeccakF: Keccackf1600Instructions<F>,
{
    chip: KeccakF,
    phantom: PhantomData<F>,
}

impl<F, KeccakF> Chip<F> for Sha3_256<F, KeccakF>
where
    F: PrimeField,
    KeccakF: Keccackf1600Instructions<F>,
{
    type Config = <KeccakF as Chip<F>>::Config;
    type Loaded = <KeccakF as Chip<F>>::Loaded;
    fn config(&self) -> &Self::Config { unreachable!() 

}
    fn loaded(&self) -> &Self::Loaded { unreachable!() 

}
}

impl<F, KeccakF> Sha3_256<F, KeccakF>
where
    F: PrimeField,
    KeccakF: Keccackf1600Instructions<F>,
{
    /// Generates a new chip from the packed chip.
    pub fn new(chip: KeccakF) -> Self {
        Self {
            chip,
            phantom: PhantomData,
        }
    }

    /// Digests the `hash_input` in circuit and returns the assigned output.
    pub fn digest(
        &self,
        layouter: &mut impl Layouter<F>,
        hash_input: &[Value<u8>],
    ) -> Result<(Vec<KeccakF::AssignedByte>, KeccakF::Digest), Error> { unreachable!() 


}
}

/// A wrapper gadget that computs a Keccak_256 digest.
#[derive(Debug, Clone)]
pub struct Keccak256<F, KeccakF>
where
    F: PrimeField,
    KeccakF: Keccackf1600Instructions<F>,
{
    chip: KeccakF,
    phantom: PhantomData<F>,
}

impl<F, KeccakF> Chip<F> for Keccak256<F, KeccakF>
where
    F: PrimeField,
    KeccakF: Keccackf1600Instructions<F>,
{
    type Config = <KeccakF as Chip<F>>::Config;
    type Loaded = <KeccakF as Chip<F>>::Loaded;
    fn config(&self) -> &Self::Config { unreachable!() 

}
    fn loaded(&self) -> &Self::Loaded { unreachable!() 

}
}

impl<F, KeccakF> Keccak256<F, KeccakF>
where
    F: PrimeField,
    KeccakF: Keccackf1600Instructions<F>,
{
    /// Generates a new chip from the packed chip.
    pub fn new(chip: KeccakF) -> Self {
        Self {
            chip,
            phantom: PhantomData,
        }
    }

    /// Digests the `hash_input` in circuit. Takes the input in unassigned form,
    /// and returns both the assigned input and the assigned output (digest).
    pub fn digest(
        &self,
        layouter: &mut impl Layouter<F>,
        hash_input: &[Value<u8>],
    ) -> Result<(Vec<KeccakF::AssignedByte>, KeccakF::Digest), Error> { unreachable!() 


}
}

// The load function only needs to be defined for either Keccak or Sha, since
// they share the same tables.
impl<F: PrimeField> Keccak256<F, PackedChip<F>> {
    /// Loads the tables of the underlying packed chip.
    pub fn load_table(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        self.chip.load_table(layouter)
    }
}
