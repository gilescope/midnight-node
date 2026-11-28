//! This file implements a chip providing support for in-circuit evaluation of
//! the SHA512 hash function.
//!
//! Throughout the file, we use the notation from NIST FIPS PUB 180-4:
//! <https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.180-4.pdf> (Section 6.2).
//!
//! This implementation uses the amazing trick of a plain-spreaded table,
//! devised by the Zcash team (to the best of our knowledge):
//! See <https://zcash.github.io/halo2/design/gadgets/sha256/table16.html>.
//!
//! In a nutshell, the "spreaded" form of a u64 is the u128 resulting from
//! inserting a zero between all its bits. For example, the spreaded version
//! of 13 = 0b1101 is 0b01010001 = 81.
//!                     ^ ^ ^ ^
//! We denote the spreaded form of a value X: u64 by ~X: u128.
//!
//! The spreaded form can be used to enforce bit-wise operations very
//! efficiently, essentially with a single native field addition (which can be
//! seen as an integer addition since values are guaranteed to not wrap-around
//! the native modulus).
//!
//! For example, the bit-wise XOR of two values X and Y is encoded in the
//! even bits of ~X + ~Y (and the odd bits encode their bit-wise AND).
//! Thus, for X, Y in [0, 2^64), Z = X ⊕ Y can be enforced as
//! ~Z + 2 * ~W = ~X + ~Y and Z, W in [0, 2^64); where W is an auxiliary
//! variable. The consistency between X, Y, Z, W and ~X, ~Y, ~Z, ~W (and, by the
//! way, their range condition) be enforced with a lookup table.
//!
//! In this chip we use a lookup table with 3 columns of the form (n, X, ~X)
//! which guarantees that ~X is the spreaded form of X and that X has n-bits,
//! i.e. X in [0, 2^n).
//!
//! Our 64-bit values are represented in limbs of at most 13 bits. This allows
//! us to have a small table with (only) values in [1, 2, 3, 4, 5, 6, 10, 11,
//! 12, 13].
//!
//! We have 2 parallel lookups, which allow us to call such plain-spreaded table
//! twice per row; on columns named (T0, A0, A1) and (T1, A2, A3).

use ff::PrimeField;
use midnight_proofs::{
    circuit::{Chip, Layouter, Region, Value},
    plonk::{
        Advice, Column, ConstraintSystem, Constraints, Error, Expression, Fixed, Selector,
        TableColumn,
    },
    poly::Rotation,
};
use num_integer::Integer;

use crate::{
    field::{decomposition::chip::P2RDecompositionChip, NativeChip, NativeGadget},
    hash::sha512::{
        types::{
            AssignedMessageWord, AssignedPlain, AssignedPlainSpreaded, AssignedSpreaded,
            CompressionState, LimbsOfA, LimbsOfE,
        },
        utils::{
            expr_pow2_ip, expr_pow4_ip, gen_spread_table, get_even_and_odd_bits, negate_spreaded,
            spread, spreaded_Sigma_0, spreaded_Sigma_1, spreaded_maj, spreaded_sigma_0,
            spreaded_sigma_1, u64_in_be_limbs, MASK_EVN_128,
        },
    },
    instructions::{assignments::AssignmentInstructions, DecompositionInstructions},
    types::{AssignedByte, AssignedNative},
    utils::{
        util::{fe_to_u128, fe_to_u64, u128_to_fe, u64_to_fe},
        ComposableChip,
    },
};

/// Number of advice columns used by the identities of the SHA512 chip.
pub const NB_SHA512_ADVICE_COLS: usize = 8;

/// Number of fixed columns used by the identities of the SHA512 chip.
pub const NB_SHA512_FIXED_COLS: usize = 2;

#[rustfmt::skip]
const ROUND_CONSTANTS: [u64; 80] = [
    0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f, 0xe9b5dba58189dbbc,
    0x3956c25bf348b538, 0x59f111f1b605d019, 0x923f82a4af194f9b, 0xab1c5ed5da6d8118,
    0xd807aa98a3030242, 0x12835b0145706fbe, 0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235, 0xc19bf174cf692694,
    0xe49b69c19ef14ad2, 0xefbe4786384f25e3, 0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65,
    0x2de92c6f592b0275, 0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5,
    0x983e5152ee66dfab, 0xa831c66d2db43210, 0xb00327c898fb213f, 0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2, 0xd5a79147930aa725, 0x06ca6351e003826f, 0x142929670a0e6e70,
    0x27b70a8546d22ffc, 0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed, 0x53380d139d95b3df,
    0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6, 0x92722c851482353b,
    0xa2bfe8a14cf10364, 0xa81a664bbc423001, 0xc24b8b70d0f89791, 0xc76c51a30654be30,
    0xd192e819d6ef5218, 0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8, 0x1e376c085141ab53, 0x2748774cdf8eeb99, 0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb, 0x5b9cca4f7763e373, 0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc, 0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec,
    0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915, 0xc67178f2e372532b,
    0xca273eceea26619c, 0xd186b8c721c0c207, 0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178,
    0x06f067aa72176fba, 0x0a637dc5a2c898a6, 0x113f9804bef90dae, 0x1b710b35131c471b,
    0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc, 0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6, 0x597f299cfc657e2a, 0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
];

#[rustfmt::skip]
const IV: [u64; 8] = [
    0x6a09e667f3bcc908, 0xbb67ae8584caa73b, 0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1,
    0x510e527fade682d1, 0x9b05688c2b3e6c1f, 0x1f83d9abfb41bd6b, 0x5be0cd19137e2179,
];

/// Tag for the even and odd 13x4-12 decompositions.
enum Parity {
    Evn,
    Odd,
}

/// Plain-Spreaded lookup table.
#[derive(Clone, Debug)]
struct SpreadTable {
    nbits_col: TableColumn,
    plain_col: TableColumn,
    sprdd_col: TableColumn,
}

/// Configuration of Sha512Chip.
#[derive(Clone, Debug)]
pub struct Sha512Config {
    advice_cols: [Column<Advice>; NB_SHA512_ADVICE_COLS],
    fixed_cols: [Column<Fixed>; NB_SHA512_FIXED_COLS],

    q_lookup: Selector,
    table: SpreadTable,

    q_maj: Selector,
    q_half_ch: Selector,
    q_Sigma_0: Selector,
    q_Sigma_1: Selector,
    q_sigma_0: Selector,
    q_sigma_1: Selector,

    q_13x4_12: Selector,
    q_13_12_5_6_13_13_2: Selector,
    q_13_10_13_10_4_13_1: Selector,
    q_3_13x3_3_11_1_1_5_1: Selector,
    q_add_mod_2_64: Selector,
}

/// Chip for SHA512.
#[derive(Clone, Debug)]
pub struct Sha512Chip<F: PrimeField> {
    config: Sha512Config,
    pub(super) native_gadget: NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>>,
}

impl<F: PrimeField> Chip<F> for Sha512Chip<F> {
    type Config = Sha512Config;
    type Loaded = ();

    fn config(&self) -> &Self::Config {
        &self.config
    }

    fn loaded(&self) -> &Self::Loaded { unreachable!() 

}
}

impl<F: PrimeField> ComposableChip<F> for Sha512Chip<F> {
    type SharedResources = (
        [Column<Advice>; NB_SHA512_ADVICE_COLS],
        [Column<Fixed>; NB_SHA512_FIXED_COLS],
    );

    type InstructionDeps = NativeGadget<F, P2RDecompositionChip<F>, NativeChip<F>>;

    fn new(config: &Sha512Config, native_gadget: &Self::InstructionDeps) -> Self {
        Self {
            config: config.clone(),
            native_gadget: native_gadget.clone(),
        }
    }

    fn configure(
        meta: &mut ConstraintSystem<F>,
        shared_res: &Self::SharedResources,
    ) -> Sha512Config {
        let fixed_cols = shared_res.1;

        // Columns A0 and A2 do not need to be copy-enabled.
        // We have the convention that chips enable copy in a prefix of their shared
        // advice columns. Thus we let A0 and A2 be the last two columns of the given
        // shared resources.
        let advice_cols = [6, 0, 7, 1, 2, 3, 4, 5].map(|i| shared_res.0[i]);
        for (i, column) in advice_cols.iter().enumerate() {
            if i != 0 && i != 2 {
                meta.enable_equality(*column);
            }
        }

        let q_lookup = meta.complex_selector();
        let table = SpreadTable {
            nbits_col: meta.lookup_table_column(),
            plain_col: meta.lookup_table_column(),
            sprdd_col: meta.lookup_table_column(),
        };

        let q_maj = meta.selector();
        let q_half_ch = meta.selector();
        let q_Sigma_0 = meta.selector();
        let q_Sigma_1 = meta.selector();
        let q_sigma_0 = meta.selector();
        let q_sigma_1 = meta.selector();

        let q_13x4_12 = meta.selector();
        let q_13_12_5_6_13_13_2 = meta.selector();
        let q_13_10_13_10_4_13_1 = meta.selector();
        let q_3_13x3_3_11_1_1_5_1 = meta.selector();
        let q_add_mod_2_64 = meta.selector();

        (0..2).for_each(|idx| {
            meta.lookup("plain-spreaded lookup", |meta| {
                let q_lookup = meta.query_selector(q_lookup);

                let nbits = meta.query_fixed(fixed_cols[idx], Rotation(0));
                let plain = meta.query_advice(advice_cols[2 * idx], Rotation(0));
                let sprdd = meta.query_advice(advice_cols[2 * idx + 1], Rotation(0));

                vec![
                    (q_lookup.clone() * nbits, table.nbits_col),
                    (q_lookup.clone() * plain, table.plain_col),
                    (q_lookup * sprdd, table.sprdd_col),
                ]
            });
        });

        meta.create_gate("Maj(A, B, C)", |meta| {
            // See function `maj` for a description of the following layout.
            let sA = meta.query_advice(advice_cols[5], Rotation(-1));
            let sB = meta.query_advice(advice_cols[6], Rotation(-1));
            let sC = meta.query_advice(advice_cols[5], Rotation(0));
            let s_odd_13a = meta.query_advice(advice_cols[1], Rotation(-1));
            let s_odd_13b = meta.query_advice(advice_cols[1], Rotation(0));
            let s_odd_13c = meta.query_advice(advice_cols[1], Rotation(1));
            let s_odd_13d = meta.query_advice(advice_cols[1], Rotation(2));
            let s_odd_12 = meta.query_advice(advice_cols[1], Rotation(3));
            let s_evn_13a = meta.query_advice(advice_cols[3], Rotation(-1));
            let s_evn_13b = meta.query_advice(advice_cols[3], Rotation(0));
            let s_evn_13c = meta.query_advice(advice_cols[3], Rotation(1));
            let s_evn_13d = meta.query_advice(advice_cols[3], Rotation(2));
            let s_evn_12 = meta.query_advice(advice_cols[3], Rotation(3));

            let s_evn = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_evn_13a, &s_evn_13b, &s_evn_13c, &s_evn_13d, &s_evn_12],
            );
            let s_odd = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_odd_13a, &s_odd_13b, &s_odd_13c, &s_odd_13d, &s_odd_12],
            );

            let id = (sA + sB + sC) - (s_evn + Expression::from(2) * s_odd);

            Constraints::with_selector(q_maj, vec![("Maj", id)])
        });

        meta.create_gate("half Ch(E, F, G)", |meta| {
            // See function `ch` for a description of the following layout.
            let sX = meta.query_advice(advice_cols[5], Rotation(-1));
            let sY = meta.query_advice(advice_cols[6], Rotation(-1));
            let s_odd_13a = meta.query_advice(advice_cols[1], Rotation(-1));
            let s_odd_13b = meta.query_advice(advice_cols[1], Rotation(0));
            let s_odd_13c = meta.query_advice(advice_cols[1], Rotation(1));
            let s_odd_13d = meta.query_advice(advice_cols[1], Rotation(2));
            let s_odd_12 = meta.query_advice(advice_cols[1], Rotation(3));
            let s_evn_13a = meta.query_advice(advice_cols[3], Rotation(-1));
            let s_evn_13b = meta.query_advice(advice_cols[3], Rotation(0));
            let s_evn_13c = meta.query_advice(advice_cols[3], Rotation(1));
            let s_evn_13d = meta.query_advice(advice_cols[3], Rotation(2));
            let s_evn_12 = meta.query_advice(advice_cols[3], Rotation(3));
            let summand_1 = meta.query_advice(advice_cols[4], Rotation(0));
            let summand_2 = meta.query_advice(advice_cols[5], Rotation(0));
            let sum = meta.query_advice(advice_cols[6], Rotation(0));

            let s_evn = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_evn_13a, &s_evn_13b, &s_evn_13c, &s_evn_13d, &s_evn_12],
            );
            let s_odd = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_odd_13a, &s_odd_13b, &s_odd_13c, &s_odd_13d, &s_odd_12],
            );

            let sprdd_id = (sX + sY) - (s_evn + Expression::from(2) * s_odd);
            let sum_id = (summand_1 + summand_2) - sum;

            Constraints::with_selector(
                q_half_ch,
                vec![
                    ("Half-Ch spreadded", sprdd_id),
                    ("Half Ch sum (2 terms)", sum_id),
                ],
            )
        });

        meta.create_gate("Σ₀(A)", |meta| {
            // See function `Sigma_0` for a description of the following layout.
            let s13a = meta.query_advice(advice_cols[5], Rotation(-1));
            let s12 = meta.query_advice(advice_cols[6], Rotation(-1));
            let s05 = meta.query_advice(advice_cols[5], Rotation(0));
            let s06 = meta.query_advice(advice_cols[6], Rotation(0));
            let s13b = meta.query_advice(advice_cols[5], Rotation(1));
            let s13c = meta.query_advice(advice_cols[6], Rotation(1));
            let s02 = meta.query_advice(advice_cols[5], Rotation(2));
            let s_evn_13a = meta.query_advice(advice_cols[1], Rotation(-1));
            let s_evn_13b = meta.query_advice(advice_cols[1], Rotation(0));
            let s_evn_13c = meta.query_advice(advice_cols[1], Rotation(1));
            let s_evn_13d = meta.query_advice(advice_cols[1], Rotation(2));
            let s_evn_12 = meta.query_advice(advice_cols[1], Rotation(3));
            let s_odd_13a = meta.query_advice(advice_cols[3], Rotation(-1));
            let s_odd_13b = meta.query_advice(advice_cols[3], Rotation(0));
            let s_odd_13c = meta.query_advice(advice_cols[3], Rotation(1));
            let s_odd_13d = meta.query_advice(advice_cols[3], Rotation(2));
            let s_odd_12 = meta.query_advice(advice_cols[3], Rotation(3));

            let s_1st_rot = expr_pow4_ip(
                [51, 38, 36, 23, 11, 6, 0],
                [&s13b, &s13c, &s02, &s13a, &s12, &s05, &s06],
            );
            let s_2nd_rot = expr_pow4_ip(
                [58, 45, 32, 30, 17, 5, 0],
                [&s06, &s13b, &s13c, &s02, &s13a, &s12, &s05],
            );
            let s_3rd_rot = expr_pow4_ip(
                [59, 53, 40, 27, 25, 12, 0],
                [&s05, &s06, &s13b, &s13c, &s02, &s13a, &s12],
            );

            let s_evn = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_evn_13a, &s_evn_13b, &s_evn_13c, &s_evn_13d, &s_evn_12],
            );
            let s_odd = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_odd_13a, &s_odd_13b, &s_odd_13c, &s_odd_13d, &s_odd_12],
            );

            let id = (s_1st_rot + s_2nd_rot + s_3rd_rot) - (s_evn + Expression::from(2) * s_odd);

            Constraints::with_selector(q_Sigma_0, vec![("Sigma_0", id)])
        });

        meta.create_gate("Σ₁(E)", |meta| {
            // See function `Sigma_1` for a description of the following layout.
            let s13a = meta.query_advice(advice_cols[5], Rotation(-1));
            let s10a = meta.query_advice(advice_cols[6], Rotation(-1));
            let s13b = meta.query_advice(advice_cols[5], Rotation(0));
            let s10b = meta.query_advice(advice_cols[6], Rotation(0));
            let s04 = meta.query_advice(advice_cols[5], Rotation(1));
            let s13c = meta.query_advice(advice_cols[6], Rotation(1));
            let s01 = meta.query_advice(advice_cols[5], Rotation(2));
            let s_evn_13a = meta.query_advice(advice_cols[1], Rotation(-1));
            let s_evn_13b = meta.query_advice(advice_cols[1], Rotation(0));
            let s_evn_13c = meta.query_advice(advice_cols[1], Rotation(1));
            let s_evn_13d = meta.query_advice(advice_cols[1], Rotation(2));
            let s_evn_12 = meta.query_advice(advice_cols[1], Rotation(3));
            let s_odd_13a = meta.query_advice(advice_cols[3], Rotation(-1));
            let s_odd_13b = meta.query_advice(advice_cols[3], Rotation(0));
            let s_odd_13c = meta.query_advice(advice_cols[3], Rotation(1));
            let s_odd_13d = meta.query_advice(advice_cols[3], Rotation(2));
            let s_odd_12 = meta.query_advice(advice_cols[3], Rotation(3));

            let s_1st_rot = expr_pow4_ip(
                [51, 50, 37, 27, 14, 4, 0],
                [&s13c, &s01, &s13a, &s10a, &s13b, &s10b, &s04],
            );
            let s_2nd_rot = expr_pow4_ip(
                [60, 47, 46, 33, 23, 10, 0],
                [&s04, &s13c, &s01, &s13a, &s10a, &s13b, &s10b],
            );
            let s_3rd_rot = expr_pow4_ip(
                [51, 41, 37, 24, 23, 10, 0],
                [&s13b, &s10b, &s04, &s13c, &s01, &s13a, &s10a],
            );

            let s_evn = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_evn_13a, &s_evn_13b, &s_evn_13c, &s_evn_13d, &s_evn_12],
            );
            let s_odd = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_odd_13a, &s_odd_13b, &s_odd_13c, &s_odd_13d, &s_odd_12],
            );

            let id = (s_1st_rot + s_2nd_rot + s_3rd_rot) - (s_evn + Expression::from(2) * s_odd);

            Constraints::with_selector(q_Sigma_1, vec![("Sigma_1", id)])
        });

        meta.create_gate("σ₀(W)", |meta| {
            // See function `sigma_0` for a description of the following layout.
            let s03a = meta.query_advice(advice_cols[5], Rotation(-1));
            let s13a = meta.query_advice(advice_cols[6], Rotation(-1));
            let s13b = meta.query_advice(advice_cols[5], Rotation(0));
            let s13c = meta.query_advice(advice_cols[6], Rotation(0));
            let s03b = meta.query_advice(advice_cols[5], Rotation(1));
            let s11 = meta.query_advice(advice_cols[6], Rotation(1));
            let s01a = meta.query_advice(advice_cols[5], Rotation(2));
            let s01b = meta.query_advice(advice_cols[6], Rotation(2));
            let s05 = meta.query_advice(advice_cols[5], Rotation(3));
            let s01c = meta.query_advice(advice_cols[6], Rotation(3));
            let s_evn_13a = meta.query_advice(advice_cols[1], Rotation(-1));
            let s_evn_13b = meta.query_advice(advice_cols[1], Rotation(0));
            let s_evn_13c = meta.query_advice(advice_cols[1], Rotation(1));
            let s_evn_13d = meta.query_advice(advice_cols[1], Rotation(2));
            let s_evn_12 = meta.query_advice(advice_cols[1], Rotation(3));
            let s_odd_13a = meta.query_advice(advice_cols[3], Rotation(-1));
            let s_odd_13b = meta.query_advice(advice_cols[3], Rotation(0));
            let s_odd_13c = meta.query_advice(advice_cols[3], Rotation(1));
            let s_odd_13d = meta.query_advice(advice_cols[3], Rotation(2));
            let s_odd_12 = meta.query_advice(advice_cols[3], Rotation(3));

            let s_1st_shift = expr_pow4_ip(
                [54, 41, 28, 15, 12, 1, 0],
                [&s03a, &s13a, &s13b, &s13c, &s03b, &s11, &s01a],
            );
            let s_2nd_rot = expr_pow4_ip(
                [63, 60, 47, 34, 21, 18, 7, 6, 5, 0],
                [
                    &s01c, &s03a, &s13a, &s13b, &s13c, &s03b, &s11, &s01a, &s01b, &s05,
                ],
            );
            let s_3rd_rot = expr_pow4_ip(
                [63, 62, 57, 56, 53, 40, 27, 14, 11, 0],
                [
                    &s01a, &s01b, &s05, &s01c, &s03a, &s13a, &s13b, &s13c, &s03b, &s11,
                ],
            );

            let s_evn = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_evn_13a, &s_evn_13b, &s_evn_13c, &s_evn_13d, &s_evn_12],
            );
            let s_odd = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_odd_13a, &s_odd_13b, &s_odd_13c, &s_odd_13d, &s_odd_12],
            );

            let id = (s_1st_shift + s_2nd_rot + s_3rd_rot) - (s_evn + Expression::from(2) * s_odd);

            Constraints::with_selector(q_sigma_0, vec![("sigma_0", id)])
        });

        meta.create_gate("σ₁(W)", |meta| {
            // See function `sigma_1` for a description of the following layout.
            let s03a = meta.query_advice(advice_cols[5], Rotation(-1));
            let s13a = meta.query_advice(advice_cols[6], Rotation(-1));
            let s13b = meta.query_advice(advice_cols[5], Rotation(0));
            let s13c = meta.query_advice(advice_cols[6], Rotation(0));
            let s03b = meta.query_advice(advice_cols[5], Rotation(1));
            let s11 = meta.query_advice(advice_cols[6], Rotation(1));
            let s01a = meta.query_advice(advice_cols[5], Rotation(2));
            let s01b = meta.query_advice(advice_cols[6], Rotation(2));
            let s05 = meta.query_advice(advice_cols[5], Rotation(3));
            let s01c = meta.query_advice(advice_cols[6], Rotation(3));
            let s_evn_13a = meta.query_advice(advice_cols[1], Rotation(-1));
            let s_evn_13b = meta.query_advice(advice_cols[1], Rotation(0));
            let s_evn_13c = meta.query_advice(advice_cols[1], Rotation(1));
            let s_evn_13d = meta.query_advice(advice_cols[1], Rotation(2));
            let s_evn_12 = meta.query_advice(advice_cols[1], Rotation(3));
            let s_odd_13a = meta.query_advice(advice_cols[3], Rotation(-1));
            let s_odd_13b = meta.query_advice(advice_cols[3], Rotation(0));
            let s_odd_13c = meta.query_advice(advice_cols[3], Rotation(1));
            let s_odd_13d = meta.query_advice(advice_cols[3], Rotation(2));
            let s_odd_12 = meta.query_advice(advice_cols[3], Rotation(3));

            let s_1st_shift = expr_pow4_ip(
                [55, 42, 29, 16, 13, 2, 1, 0],
                [&s03a, &s13a, &s13b, &s13c, &s03b, &s11, &s01a, &s01b],
            );
            let s_2nd_rot = expr_pow4_ip(
                [53, 52, 51, 46, 45, 42, 29, 16, 3, 0],
                [
                    &s11, &s01a, &s01b, &s05, &s01c, &s03a, &s13a, &s13b, &s13c, &s03b,
                ],
            );
            let s_3rd_rot = expr_pow4_ip(
                [51, 38, 25, 22, 11, 10, 9, 4, 3, 0],
                [
                    &s13a, &s13b, &s13c, &s03b, &s11, &s01a, &s01b, &s05, &s01c, &s03a,
                ],
            );

            let s_evn = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_evn_13a, &s_evn_13b, &s_evn_13c, &s_evn_13d, &s_evn_12],
            );
            let s_odd = expr_pow4_ip(
                [51, 38, 25, 12, 0],
                [&s_odd_13a, &s_odd_13b, &s_odd_13c, &s_odd_13d, &s_odd_12],
            );

            let id = (s_1st_shift + s_2nd_rot + s_3rd_rot) - (s_evn + Expression::from(2) * s_odd);

            Constraints::with_selector(q_sigma_1, vec![("sigma_1", id)])
        });

        meta.create_gate("13x4-12 decomposition", |meta| {
            // See function `assign_sprdd_13x4_12` for a description of the following
            // layout.
            let p13a = meta.query_advice(advice_cols[0], Rotation(-1));
            let p13b = meta.query_advice(advice_cols[0], Rotation(0));
            let p13c = meta.query_advice(advice_cols[0], Rotation(1));
            let p13d = meta.query_advice(advice_cols[0], Rotation(2));
            let p12 = meta.query_advice(advice_cols[0], Rotation(3));
            let output = meta.query_advice(advice_cols[4], Rotation(-1));

            let id = expr_pow2_ip([51, 38, 25, 12, 0], [&p13a, &p13b, &p13c, &p13d, &p12]) - output;

            Constraints::with_selector(q_13x4_12, vec![("13x4-12 decomposition", id)])
        });

        meta.create_gate("13-12-5-6-13-13-2 decomposition", |meta| {
            // See function `prepare_A` for a description of the following layout.
            let p13a = meta.query_advice(advice_cols[0], Rotation(-1));
            let p12 = meta.query_advice(advice_cols[2], Rotation(-1));
            let p05 = meta.query_advice(advice_cols[0], Rotation(0));
            let p06 = meta.query_advice(advice_cols[2], Rotation(0));
            let p13b = meta.query_advice(advice_cols[0], Rotation(1));
            let p13c = meta.query_advice(advice_cols[2], Rotation(1));
            let p02 = meta.query_advice(advice_cols[0], Rotation(2));
            let s13a = meta.query_advice(advice_cols[1], Rotation(-1));
            let s12 = meta.query_advice(advice_cols[3], Rotation(-1));
            let s05 = meta.query_advice(advice_cols[1], Rotation(0));
            let s06 = meta.query_advice(advice_cols[3], Rotation(0));
            let s13b = meta.query_advice(advice_cols[1], Rotation(1));
            let s13c = meta.query_advice(advice_cols[3], Rotation(1));
            let s02 = meta.query_advice(advice_cols[1], Rotation(2));
            let plain = meta.query_advice(advice_cols[4], Rotation(-1));
            let sprdd = meta.query_advice(advice_cols[4], Rotation(0));

            let plain_id = expr_pow2_ip(
                [51, 39, 34, 28, 15, 2, 0],
                [&p13a, &p12, &p05, &p06, &p13b, &p13c, &p02],
            ) - plain;
            let sprdd_id = expr_pow4_ip(
                [51, 39, 34, 28, 15, 2, 0],
                [&s13a, &s12, &s05, &s06, &s13b, &s13c, &s02],
            ) - sprdd;

            Constraints::with_selector(
                q_13_12_5_6_13_13_2,
                vec![
                    ("13_12_5_6_13_13_2 decomposition plain", plain_id),
                    ("13_12_5_6_13_13_2 decomposition sprdd", sprdd_id),
                ],
            )
        });

        meta.create_gate("13-10-13-10-4-13-1 decomposition", |meta| {
            // See function `prepare_E` for a description of the following layout.
            let p13a = meta.query_advice(advice_cols[0], Rotation(-1));
            let p10a = meta.query_advice(advice_cols[2], Rotation(-1));
            let p13b = meta.query_advice(advice_cols[0], Rotation(0));
            let p10b = meta.query_advice(advice_cols[2], Rotation(0));
            let p04 = meta.query_advice(advice_cols[0], Rotation(1));
            let p13c = meta.query_advice(advice_cols[2], Rotation(1));
            let p01 = meta.query_advice(advice_cols[0], Rotation(2));
            let s13a = meta.query_advice(advice_cols[1], Rotation(-1));
            let s10a = meta.query_advice(advice_cols[3], Rotation(-1));
            let s13b = meta.query_advice(advice_cols[1], Rotation(0));
            let s10b = meta.query_advice(advice_cols[3], Rotation(0));
            let s04 = meta.query_advice(advice_cols[1], Rotation(1));
            let s13c = meta.query_advice(advice_cols[3], Rotation(1));
            let s01 = meta.query_advice(advice_cols[1], Rotation(2));
            let plain = meta.query_advice(advice_cols[4], Rotation(-1));
            let sprdd = meta.query_advice(advice_cols[4], Rotation(0));

            let plain_id = expr_pow2_ip(
                [51, 41, 28, 18, 14, 1, 0],
                [&p13a, &p10a, &p13b, &p10b, &p04, &p13c, &p01],
            ) - plain;
            let sprdd_id = expr_pow4_ip(
                [51, 41, 28, 18, 14, 1, 0],
                [&s13a, &s10a, &s13b, &s10b, &s04, &s13c, &s01],
            ) - sprdd;

            Constraints::with_selector(
                q_13_10_13_10_4_13_1,
                vec![
                    ("13_10_13_10_4_13_1 decomposition plain", plain_id),
                    ("13_10_13_10_4_13_1 decomposition sprdd", sprdd_id),
                ],
            )
        });

        meta.create_gate("3-13x3-3-11-1-1-5-1 decomposition", |meta| {
            // See function `prepare_message_word` for a description of the following
            // layout.
            let w03a = meta.query_advice(advice_cols[0], Rotation(-1));
            let w13a = meta.query_advice(advice_cols[2], Rotation(-1));
            let w13b = meta.query_advice(advice_cols[0], Rotation(0));
            let w13c = meta.query_advice(advice_cols[2], Rotation(0));
            let w03b = meta.query_advice(advice_cols[0], Rotation(1));
            let w11 = meta.query_advice(advice_cols[2], Rotation(1));
            let w01a = meta.query_advice(advice_cols[7], Rotation(-1));
            let w01b = meta.query_advice(advice_cols[7], Rotation(0));
            let w05 = meta.query_advice(advice_cols[0], Rotation(2));
            let w01c = meta.query_advice(advice_cols[7], Rotation(1));
            let plain = meta.query_advice(advice_cols[4], Rotation(-1));

            let plain_id = expr_pow2_ip(
                [61, 48, 35, 22, 19, 8, 7, 6, 1, 0],
                [
                    &w03a, &w13a, &w13b, &w13c, &w03b, &w11, &w01a, &w01b, &w05, &w01c,
                ],
            ) - plain;

            // 1-bit check for W.01a, W.01b and W.01c
            let w_01a_check = w01a.clone() * (w01a - Expression::from(1));
            let w_01b_check = w01b.clone() * (w01b - Expression::from(1));
            let w_01c_check = w01c.clone() * (w01c - Expression::from(1));

            Constraints::with_selector(
                q_3_13x3_3_11_1_1_5_1,
                vec![
                    ("q_3_13x3_3_11_1_1_5_1 decomposition ", plain_id),
                    ("W.1a 1-bit check", w_01a_check),
                    ("W.1b 1-bit check", w_01b_check),
                    ("W.1c 1-bit check", w_01c_check),
                ],
            )
        });

        meta.create_gate("add mod 2^64", |meta| {
            // See function `assign_add_mod_2_64` for a description of the following layout.
            let s0 = meta.query_advice(advice_cols[5], Rotation(-1));
            let s1 = meta.query_advice(advice_cols[6], Rotation(-1));
            let s2 = meta.query_advice(advice_cols[5], Rotation(0));
            let s3 = meta.query_advice(advice_cols[6], Rotation(0));
            let s4 = meta.query_advice(advice_cols[4], Rotation(1));
            let s5 = meta.query_advice(advice_cols[5], Rotation(1));
            let s6 = meta.query_advice(advice_cols[6], Rotation(1));

            let carry = meta.query_advice(advice_cols[2], Rotation(2));
            let result = meta.query_advice(advice_cols[4], Rotation(-1));

            let summands = [s0, s1, s2, s3, s4, s5, s6];
            let lhs = summands.into_iter().reduce(|acc, x| acc + x).unwrap();
            let rhs = result + carry * Expression::Constant(u128_to_fe(1u128 << 64));

            Constraints::with_selector(q_add_mod_2_64, vec![("add_mod_2_64", lhs - rhs)])
        });

        Sha512Config {
            advice_cols,
            fixed_cols,

            q_lookup,
            table,

            q_maj,
            q_half_ch,
            q_Sigma_0,
            q_Sigma_1,
            q_sigma_0,
            q_sigma_1,
            q_13x4_12,

            q_13_12_5_6_13_13_2,
            q_13_10_13_10_4_13_1,
            q_3_13x3_3_11_1_1_5_1,
            q_add_mod_2_64,
        }
    }

    fn load(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        let SpreadTable {
            nbits_col,
            plain_col,
            sprdd_col,
        } = self.config().table;

        layouter.assign_table(
            || "spread table",
            |mut table| {
                for (index, triple) in gen_spread_table::<F>().enumerate() {
                    table.assign_cell(|| "nbits", nbits_col, index, || Value::known(triple.0))?;
                    table.assign_cell(|| "plain", plain_col, index, || Value::known(triple.1))?;
                    table.assign_cell(|| "sprdd", sprdd_col, index, || Value::known(triple.2))?;
                }
                Ok(())
            },
        )
    }
}

impl<F: PrimeField> Sha512Chip<F> {
    /// In-circuit SHA512 computation, the protagonist of this chip.
    pub(super) fn sha512(
        &self,
        layouter: &mut impl Layouter<F>,
        input_bytes: &[AssignedByte<F>],
    ) -> Result<[AssignedPlain<F, 64>; 8], Error> { unreachable!() 


















}

    /// Pads the input byte array to be a multiple of 128 bytes (1024 bits).
    fn pad(
        &self,
        layouter: &mut impl Layouter<F>,
        bytes: &[AssignedByte<F>],
    ) -> Result<Vec<AssignedByte<F>>, Error> { unreachable!() 











}

    /// Given a byte array of exactly 128 bytes, this function converts it into
    /// a block of 16 `AssignedPlain` values, each (64 bits) value representing
    /// 8 bytes in big-endian.
    pub(super) fn block_from_bytes(
        &self,
        layouter: &mut impl Layouter<F>,
        bytes: &[AssignedByte<F>; 128],
    ) -> Result<[AssignedPlain<F, 64>; 16], Error> { unreachable!() 










}

    /// Takes a 1024-bits block, represented with 16 `AssignedPlain<64>` words.
    /// Outputs the 80 `AssignedPlain<64>` words Wi from SHA512's message
    /// schedule.
    pub(super) fn message_schedule(
        &self,
        layouter: &mut impl Layouter<F>,
        block: &[AssignedPlain<F, 64>; 16],
    ) -> Result<[AssignedPlain<F, 64>; 80], Error> { unreachable!() 




























}

    /// A compression round. This is called 80 times per block.
    pub(super) fn compression_round(
        &self,
        layouter: &mut impl Layouter<F>,
        state: &CompressionState<F>,
        round_k: u64,
        round_w: &AssignedPlain<F, 64>,
    ) -> Result<CompressionState<F>, Error> { unreachable!() 














































}

    /// Computes Maj(A, B, C).
    fn maj(
        &self,
        layouter: &mut impl Layouter<F>,
        sprdd_a: &AssignedSpreaded<F, 64>,
        sprdd_b: &AssignedSpreaded<F, 64>,
        sprdd_c: &AssignedSpreaded<F, 64>,
    ) -> Result<AssignedPlain<F, 64>, Error> { unreachable!() 































































}

    /// Computes Ch(E, F, G)
    fn ch(
        &self,
        layouter: &mut impl Layouter<F>,
        sprdd_E: &AssignedSpreaded<F, 64>,
        sprdd_F: &AssignedSpreaded<F, 64>,
        sprdd_G: &AssignedSpreaded<F, 64>,
    ) -> Result<AssignedPlain<F, 64>, Error> { unreachable!() 































































































}

    /// Computes Σ₀(A).
    fn Sigma_0(
        &self,
        layouter: &mut impl Layouter<F>,
        a: &LimbsOfA<F>,
    ) -> Result<AssignedPlain<F, 64>, Error> { unreachable!() 














































































}

    /// Computes Σ₁(E).
    fn Sigma_1(
        &self,
        layouter: &mut impl Layouter<F>,
        e: &LimbsOfE<F>,
    ) -> Result<AssignedPlain<F, 64>, Error> { unreachable!() 














































































}

    /// Computes σ₀(W).
    fn sigma_0(
        &self,
        layouter: &mut impl Layouter<F>,
        w: &AssignedMessageWord<F>,
    ) -> Result<AssignedPlain<F, 64>, Error> { unreachable!() 























































































}

    /// Computes σ₁(W).
    fn sigma_1(
        &self,
        layouter: &mut impl Layouter<F>,
        w: &AssignedMessageWord<F>,
    ) -> Result<AssignedPlain<F, 64>, Error> { unreachable!() 























































































}

    /// Given a u128, representing a spreaded value, this function fills a
    /// lookup table with the limbs of its even and odd parts (or vice versa)
    /// and returns the former or the latter, depending on the desired value
    /// `even_or_odd`.
    ///
    /// If `even_or_odd` = `Parity::Evn`:
    ///
    ///  | T0 |    A0   |    A1    | T1 |    A2   |    A3    |  A4 |
    ///  |----|---------|----------|----|---------|----------|-----|
    ///  | 13 | Evn.13a | ~Evn.13a | 13 | Odd.13a | ~Odd.13a | Evn |
    ///  | 13 | Evn.13b | ~Evn.13b | 13 | Odd.13b | ~Odd.13b |     | <- q_13x4_12
    ///  | 13 | Evn.13c | ~Evn.13c | 13 | Odd.13c | ~Odd.13c |     |
    ///  | 13 | Evn.13d | ~Evn.13d | 13 | Odd.13d | ~Odd.13d |     |
    ///  | 12 | Evn.12  | ~Evn.12  | 12 | Odd.12  | ~Odd.12  |     |
    ///
    /// and returns `Evn`.
    ///
    /// If `even_or_odd` = `Parity::Odd`:
    ///
    ///  | T0 |    A0   |    A1    | T1 |    A2   |    A3    |  A4 |
    ///  |----|---------|----------|----|---------|----------|-----|
    ///  | 13 | Odd.13a | ~Odd.13a | 13 | Evn.13a | ~Evn.13a | Odd |
    ///  | 13 | Odd.13b | ~Odd.13b | 13 | Evn.13b | ~Evn.13b |     | <- q_13x4_12
    ///  | 13 | Odd.13c | ~Odd.13c | 13 | Evn.13c | ~Evn.13c |     |
    ///  | 13 | Odd.13d | ~Odd.13d | 13 | Evn.13d | ~Evn.13d |     |
    ///  | 12 | Odd.12  | ~Odd.12  | 12 | Evn.12  | ~Evn.12  |     |
    ///
    /// and returns `Odd`.
    ///
    /// This function guarantees that the returned value is consistent with
    /// the values in the filled lookup table.
    fn assign_sprdd_13x4_12(
        &self,
        region: &mut Region<'_, F>,
        value: Value<u128>,
        even_or_odd: Parity,
        offset: usize,
    ) -> Result<AssignedPlain<F, 64>, Error> { unreachable!() 





































}

    /// Given a slice of at most 7 `AssignedPlain` values, it adds them
    /// modulo 2^64 and decomposes the result (named A) into (big-endian)
    /// limbs of bit sizes 13, 12, 5, 6, 13, 13 and 2.
    ///
    /// This function returns the plain and spreaded forms, as well as
    /// the spreaded limbs of A.
    fn prepare_A(
        &self,
        layouter: &mut impl Layouter<F>,
        summands: &[AssignedPlain<F, 64>],
    ) -> Result<LimbsOfA<F>, Error> { unreachable!() 













































































}

    /// Given a slice of at most 7 `AssignedPlain` values, it adds them
    /// modulo 2^64 and decomposes the result (named E) into (big-endian)
    /// limbs of bit sizes 13, 10, 13, 10, 4, 13 and 1.
    ///
    /// This function returns the plain and spreaded forms, as well as
    /// the spreaded limbs of E.
    fn prepare_E(
        &self,
        layouter: &mut impl Layouter<F>,
        summands: &[AssignedPlain<F, 64>],
    ) -> Result<LimbsOfE<F>, Error> { unreachable!() 













































































}

    /// Given a slice of at most 7 `AssignedPlain` values, this function adds
    /// them modulo 2^64 and decomposes the result (named W_i) into (big-endian)
    /// limbs of bit sizes 3, 13, 13, 13, 3, 11, 1, 1, 5 and 1.
    fn prepare_message_word(
        &self,
        layouter: &mut impl Layouter<F>,
        summands: &[AssignedPlain<F, 64>],
    ) -> Result<AssignedMessageWord<F>, Error> { unreachable!() 














































































}

    /// Given a plain u64 value, supposedly in the range [0, 2^L), assigns it
    /// in plain and spreaded form, returning an `AssignedPlainSpreaded<F, L>`.
    ///
    /// The assigned values are guaranteed to be well-formed and consistent
    /// via a lookup check at the specified offset.
    ///
    /// Note that we have two parallel lookup arguments. The caller must
    /// choose which of the two is used via the `lookup_idx`.
    /// If `lookup_idx = 0`, the lookup on columns (T0, A0, A1) will be used.
    /// If `lookup_idx = 1`, the lookup on columns (T1, A2, A3) will be used.
    ///
    /// # Unsatisfiable
    ///
    /// If the given value is not in the range [0, 2^L), the circuit will become
    /// unsatisfiable.
    fn assign_plain_and_spreaded<const L: usize>(
        &self,
        region: &mut Region<'_, F>,
        plain_val: Value<u64>,
        offset: usize,
        lookup_idx: usize,
    ) -> Result<AssignedPlainSpreaded<F, L>, Error> { unreachable!() 


















}

    /// Given a slice of at most 7 `AssignedPlain` values, this function adds
    /// them modulo 2^64.
    ///
    /// The `zero` argument is supposed to contain a fixed assigned plain
    /// containing value 0, this is not enforced in this function, it is the
    /// responsibility of the caller to do so.
    ///
    /// # Panics
    ///
    /// If the more than 7 summands are provided.
    fn assign_add_mod_2_64(
        &self,
        region: &mut Region<'_, F>,
        summands: &[AssignedPlain<F, 64>],
        zero: &AssignedPlain<F, 64>,
    ) -> Result<AssignedPlain<F, 64>, Error> { unreachable!() 






































}
}

impl<F: PrimeField> CompressionState<F> {
    /// Adds pair-wise (modulo 2^64) the fields of two compression states.
    pub fn add(
        &self,
        sha512_chip: &Sha512Chip<F>,
        layouter: &mut impl Layouter<F>,
        other: &Self,
    ) -> Result<Self, Error> { unreachable!() 






















}
}

#[cfg(any(test, feature = "testing"))]
use midnight_proofs::plonk::Instance;

#[cfg(any(test, feature = "testing"))]
use crate::{field::decomposition::chip::P2RDecompositionConfig, testing_utils::FromScratch};

#[cfg(any(test, feature = "testing"))]
impl<F: PrimeField> FromScratch<F> for Sha512Chip<F> {
    type Config = (Sha512Config, P2RDecompositionConfig);

    fn new_from_scratch(config: &Self::Config) -> Self {
        Self {
            config: config.0.clone(),
            native_gadget: NativeGadget::new_from_scratch(&config.1),
        }
    }

    fn configure_from_scratch(
        meta: &mut ConstraintSystem<F>,
        instance_columns: &[Column<Instance>; 2],
    ) -> Self::Config {
        use std::cmp::max;

        use crate::field::{
            decomposition::pow2range::Pow2RangeChip,
            native::{NB_ARITH_COLS, NB_ARITH_FIXED_COLS},
        };

        let advice_columns = (0..max(NB_ARITH_COLS, NB_SHA512_ADVICE_COLS))
            .map(|_| meta.advice_column())
            .collect::<Vec<_>>();

        let fixed_columns = (0..max(NB_ARITH_FIXED_COLS, NB_SHA512_FIXED_COLS))
            .map(|_| meta.fixed_column())
            .collect::<Vec<_>>();

        let native_config = NativeChip::configure(
            meta,
            &(
                advice_columns[..NB_ARITH_COLS].try_into().unwrap(),
                fixed_columns[..NB_ARITH_FIXED_COLS].try_into().unwrap(),
                *instance_columns,
            ),
        );

        let pow2range_config = Pow2RangeChip::configure(meta, &advice_columns[1..=4]);
        let core_decomposition_config =
            P2RDecompositionChip::configure(meta, &(native_config, pow2range_config));

        let sha512_config = Sha512Chip::configure(
            meta,
            &(
                advice_columns[..NB_SHA512_ADVICE_COLS].try_into().unwrap(),
                fixed_columns[..NB_SHA512_FIXED_COLS].try_into().unwrap(),
            ),
        );

        (sha512_config, core_decomposition_config)
    }

    fn load_from_scratch(&self, layouter: &mut impl Layouter<F>) -> Result<(), Error> {
        self.native_gadget.load_from_scratch(layouter)?;
        self.load(layouter)
    }
}
