//! The cost estimator takes high-level parameters for a circuit design, and
//! estimates the verification cost, as well as resulting proof size.

use std::{
    cell::RefCell,
    cmp::max,
    collections::{HashMap, HashSet},
    iter,
    num::ParseIntError,
    str::FromStr,
};

use ff::{Field, FromUniformBytes};
use serde::Deserialize;
use serde_derive::Serialize;

use super::Region;
use crate::{
    circuit,
    circuit::Value,
    plonk::{
        sealed, sealed::SealedPhase, Advice, Any, Any::Fixed, Assignment, Challenge, Circuit,
        Column, ConstraintSystem, Error, FirstPhase, FloorPlanner, Instance, Phase, Selector,
    },
    utils::rational::Rational,
};

/// Options to build a circuit specification to measure the cost model of.
#[derive(Debug)]
pub(crate) struct CostOptions {
    /// An advice column with the given rotations. May be repeated.
    advice: Vec<Poly>,

    /// An instance column with the given rotations. May be repeated.
    instance: Vec<Poly>,

    /// A fixed column with the given rotations. May be repeated.
    fixed: Vec<Poly>,

    /// Maximum degree of the constraint system.
    max_degree: usize,

    /// A lookup over N columns with max input degree I and max table degree T.
    /// May be repeated.
    lookup: Vec<Lookup>,

    /// A permutation over N columns. May be repeated.
    permutation: Permutation,

    /// 2^K bound on the number of rows, accounting for ZK, PIs and Lookup
    /// tables.
    pub(crate) min_k: u32,

    /// Rows count, not including table rows and not accounting for compression
    /// (where multiple regions can use the same rows).
    rows_count: usize,

    /// Table rows count, not accounting for compression (where multiple regions
    /// can use the same rows), but not much if any compression can happen with
    /// table rows anyway.
    table_rows_count: usize,

    /// Number of rows that are devoted to blinding factors and cannot be used
    /// for "computing".
    nb_unusable_rows: usize,
}

/// Structure holding polynomial related data for benchmarks
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Poly {
    /// Rotations for the given polynomial
    rotations: Vec<isize>,
}

impl FromStr for Poly {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 




}
}

/// Structure holding the Lookup related data for circuit benchmarks.
#[derive(Debug, Clone)]
struct Lookup;

impl Lookup {
    /// Returns the queries of the lookup argument
    fn queries(&self) -> impl Iterator<Item = Poly> {
        // - product commitments at x and \omega x
        // - input commitments at x and x_inv
        // - table commitments at x
        let product = "0,1".parse().unwrap();
        let input = "-1,0".parse().unwrap();
        let table = "0".parse().unwrap();

        iter::empty().chain(Some(product)).chain(Some(input)).chain(Some(table))
    }
}

/// Number of permutation enabled columns
#[derive(Debug, Clone, Deserialize, Serialize)]
struct Permutation {
    chunk_len: usize,
    columns: usize,
    /// Number of usable rows. See [here](https://zcash.github.io/halo2/design/proving-system/permutation.html#zero-knowledge-adjustment)
    u: isize,
}

impl Permutation {
    /// Returns the queries of the Permutation argument
    fn queries(&self) -> impl Iterator<Item = Poly> {
        // - at wX, X, uwX for all (except the last)
        // - at wX, X for the last
        let mut chunks: Poly = "0,1".parse().unwrap();
        chunks.rotations.push(self.u);

        let last_chunk: Poly = "0,1".parse().unwrap();

        iter::empty()
            .chain(iter::repeat(chunks).take((self.columns - 1) / self.chunk_len))
            .chain(Some(last_chunk))
    }
}

/// High-level specifications of an abstract circuit.
#[derive(Debug, Deserialize, Serialize)]
pub struct CircuitModel {
    /// Power-of-2 bound on the number of rows in the circuit.
    pub k: u32,
    /// Number of rows in the circuit (not including table rows).
    pub rows: usize,
    /// Number of table rows in the circuit.
    pub table_rows: usize,
    /// Number of rows that are devoted to blinding factors and cannot be used
    /// for "computing".
    pub nb_unusable_rows: usize,
    /// Maximum degree of the circuit.
    pub max_deg: usize,
    /// Number of advice columns.
    pub advice_columns: usize,
    /// Number of fixed columns. This includes selectors, tables (for lookups),
    /// and permutation commitments.
    pub fixed_columns: usize,
    /// Number of advice columns used in the lookup argument.
    pub lookups: usize,
    /// Equality constraint enabled columns (fixed columns are counted in
    /// `fixed_columns` value).
    pub permutations: usize,
    /// Number of distinct column queries across all gates.
    pub column_queries: usize,
    /// Number of distinct sets of points in the multiopening argument.
    pub point_sets: usize,
    /// Size of the proof for the circuit
    pub size: usize,
}

impl CostOptions {
    /// Convert [CostOptions] to [CircuitModel]. The proof sizè is computed
    /// depending on the base and scalar field size of the curve used.
    fn into_circuit_model<const COMM: usize, const SCALAR: usize>(self) -> CircuitModel { unreachable!() 






















































































}
}

/// Given a Plonk circuit, this function returns a [CircuitModel]
pub fn circuit_model<
    F: Ord + Field + FromUniformBytes<64>,
    const COMM: usize,
    const SCALAR: usize,
>(
    circuit: &impl Circuit<F>,
) -> CircuitModel { unreachable!() 


}

/// Namespace marker that signals the start of the region to measure.
///
/// Place this marker in `synthesize` (via `layouter.namespace(||
/// COST_MEASURE_START)`) immediately before the operation whose cost you want
/// to isolate.  Pair it with [`COST_MEASURE_END`].  When both markers are
/// present, `cost_model_options` reports `rows` as the span of the rows
/// assigned between the two markers rather than the full circuit row count.
pub const COST_MEASURE_START: &str = "__cost_model_measure_start__";

/// Namespace marker that signals the end of the region to measure.
///
/// See [`COST_MEASURE_START`].
pub const COST_MEASURE_END: &str = "__cost_model_measure_end__";

/// Given a circuit, this function returns [CostOptions]. If no upper bound for
/// `k` is provided, we iterate until a valid `k` is found (this might delay the
/// computation).
pub(crate) fn cost_model_options<F: Ord + Field + FromUniformBytes<64>, C: Circuit<F>>(
    circuit: &C,
) -> CostOptions { unreachable!() 

















































































































}

// DevAssembly is only used to compute the cost model, meaning that we only care
// about the number of assignments and not the assignments themselves.
// Therefore, we only keep track of the number of rows, the regions and the
// phases, and ignore we values of the trace.
struct DevAssembly<F: Field> {
    cs: ConstraintSystem<F>,
    instance_rows: RefCell<usize>,
    /// The regions in the circuit.
    regions: Vec<Region>,
    current_region: Option<Region>,
    current_phase: sealed::Phase,
    /// Set to `true` while the synthesizer is between a
    /// [`COST_MEASURE_START`] and a [`COST_MEASURE_END`] namespace marker.
    in_measured_region: bool,
    /// Set to `true` once a [`COST_MEASURE_START`] marker has been seen.
    /// Used to switch [`cost_model_options`] into "measured-only" mode.
    has_measured_regions: bool,
}

impl<F: FromUniformBytes<64> + Ord> DevAssembly<F> {
    /// Runs a synthetic keygen-and-prove operation on the given circuit,
    /// collecting data about the constraints and their assignments.
    pub fn run<ConcreteCircuit: Circuit<F>>(circuit: &ConcreteCircuit) -> Result<Self, Error> { unreachable!() 

































}
}

impl<F: Field> DevAssembly<F> {
    fn in_phase<P: Phase>(&self, phase: P) -> bool { unreachable!() 

}
}

impl<F: Field> Assignment<F> for DevAssembly<F> {
    fn enter_region<NR, N>(&mut self, name: N)
    where
        NR: Into<String>,
        N: FnOnce() -> NR,
    { unreachable!() 














}

    fn annotate_column<A, AR>(&mut self, _annotation: A, _column: Column<Any>)
    where
        A: FnOnce() -> AR,
        AR: Into<String>,
    { unreachable!() 

}

    fn exit_region(&mut self) { unreachable!() 





}

    fn enable_selector<A, AR>(&mut self, _: A, selector: &Selector, row: usize) -> Result<(), Error>
    where
        A: FnOnce() -> AR,
        AR: Into<String>,
    { unreachable!() 











}

    fn query_instance(&self, _column: Column<Instance>, _row: usize) -> Result<Value<F>, Error> { unreachable!() 

}

    fn assign_advice<V, VR, A, AR>(
        &mut self,
        _: A,
        column: Column<Advice>,
        row: usize,
        _to: V,
    ) -> Result<(), Error>
    where
        V: FnOnce() -> circuit::Value<VR>,
        VR: Into<Rational<F>>,
        A: FnOnce() -> AR,
        AR: Into<String>,
    { unreachable!() 












}

    fn assign_fixed<V, VR, A, AR>(
        &mut self,
        _: A,
        column: Column<crate::plonk::Fixed>,
        row: usize,
        _to: V,
    ) -> Result<(), Error>
    where
        V: FnOnce() -> circuit::Value<VR>,
        VR: Into<Rational<F>>,
        A: FnOnce() -> AR,
        AR: Into<String>,
    { unreachable!() 














}

    fn copy(
        &mut self,
        left_column: Column<Any>,
        left_row: usize,
        right_column: Column<Any>,
        right_row: usize,
    ) -> Result<(), crate::plonk::Error> { unreachable!() 









}

    fn fill_from_row(
        &mut self,
        _col: Column<crate::plonk::Fixed>,
        _from_row: usize,
        _to: circuit::Value<Rational<F>>,
    ) -> Result<(), Error> { unreachable!() 

}

    fn get_challenge(&self, _challenge: Challenge) -> circuit::Value<F> { unreachable!() 

}

    fn push_namespace<NR, N>(&mut self, name_fn: N)
    where
        NR: Into<String>,
        N: FnOnce() -> NR,
    { unreachable!() 







}

    fn pop_namespace(&mut self, _: Option<String>) { unreachable!() 

}
}

/// This function makes a dummy pass on the synthesize function associated to
/// the given circuit. This could be useful for checking that the circuit is
/// well-formed.
pub fn dummy_synthesize_run<F, C>(circuit: &C) -> Result<(), Error>
where
    F: Ord + Field + FromUniformBytes<64>,
    C: Circuit<F>,
{ unreachable!() 

}

#[cfg(test)]
mod tests {
    use blake2b_simd::State;
    use midnight_curves::{Bls12, Fq};
    use rand_core::{OsRng, RngCore};

    use super::*;
    use crate::{
        circuit::{Layouter, SimpleFloorPlanner},
        plonk::{
            create_proof, keygen_pk, keygen_vk_with_k, Constraints, Expression, Fixed, TableColumn,
        },
        poly::{
            kzg::{params::ParamsKZG, KZGCommitmentScheme},
            Rotation,
        },
        transcript::{CircuitTranscript, Transcript},
    };

    #[derive(Clone, Copy)]
    struct StandardPlonkConfig {
        a: Column<Advice>,
        b: Column<Advice>,
        c: Column<Advice>,
        q_a: Column<Fixed>,
        q_b: Column<Fixed>,
        q_c: Column<Fixed>,
        q_ab: Column<Fixed>,
        constant: Column<Fixed>,
        #[allow(dead_code)]
        instance: Column<Instance>,
        table_selector: Selector,
        table: TableColumn,
    }

    impl StandardPlonkConfig {
        fn configure(meta: &mut ConstraintSystem<Fq>) -> Self {
            let [a, b, c] = std::array::from_fn(|_| meta.advice_column());
            let [q_a, q_b, q_c, q_ab, constant] = std::array::from_fn(|_| meta.fixed_column());
            let instance = meta.instance_column();
            meta.enable_equality(instance);

            [a, b, c].iter().for_each(|column| meta.enable_equality(*column));

            let table_selector = meta.complex_selector();
            let sl = meta.lookup_table_column();

            meta.lookup("lookup", |meta| {
                let selector = meta.query_selector(table_selector);
                let not_selector = Expression::from(1) - selector.clone();
                let advice = meta.query_advice(a, Rotation::cur());
                vec![(selector * advice + not_selector, sl)]
            });

            meta.create_gate(
                "q_a·a + q_b·b + q_c·c + q_ab·a·b + constant + instance = 0",
                |meta| {
                    let [a, b, c] =
                        [a, b, c].map(|column| meta.query_advice(column, Rotation::cur()));
                    let [q_a, q_b, q_c, q_ab, constant] = [q_a, q_b, q_c, q_ab, constant]
                        .map(|column| meta.query_fixed(column, Rotation::cur()));
                    let instance = meta.query_instance(instance, Rotation::cur());
                    Constraints::without_selector(vec![
                        q_a * &a + q_b * &b + q_c * c + q_ab * a * b + constant + instance,
                    ])
                },
            );

            StandardPlonkConfig {
                a,
                b,
                c,
                q_a,
                q_b,
                q_c,
                q_ab,
                constant,
                instance,
                table_selector,
                table: sl,
            }
        }
    }

    #[derive(Clone, Default)]
    struct StandardPlonk<const NB_PUBLIC_INPUTS: usize>(Fq);

    impl<const NB_PUBLIC_INPUTS: usize> Circuit<Fq> for StandardPlonk<NB_PUBLIC_INPUTS> {
        type Config = StandardPlonkConfig;
        type FloorPlanner = SimpleFloorPlanner;
        #[cfg(feature = "circuit-params")]
        type Params = ();

        fn without_witnesses(&self) -> Self {
            Self::default()
        }

        fn configure(meta: &mut ConstraintSystem<Fq>) -> Self::Config {
            StandardPlonkConfig::configure(meta)
        }

        fn synthesize(
            &self,
            config: Self::Config,
            mut layouter: impl Layouter<Fq>,
        ) -> Result<(), Error> {
            layouter.assign_table(
                || "8-bit table",
                |mut table| {
                    for row in 0u64..(1 << 8) {
                        table.assign_cell(
                            || format!("row {row}"),
                            config.table,
                            row as usize,
                            || Value::known(Fq::from(row + 1)),
                        )?;
                    }

                    Ok(())
                },
            )?;

            layouter.assign_region(
                || "",
                |mut region| {
                    config.table_selector.enable(&mut region, 0)?;
                    region.assign_advice(|| "", config.a, 0, || Value::known(self.0))?;
                    region.assign_fixed(|| "", config.q_a, 0, || Value::known(-Fq::ONE))?;

                    region.assign_advice(|| "", config.a, 1, || Value::known(-Fq::from(5u64)))?;
                    for (idx, column) in (1..).zip([
                        config.q_a,
                        config.q_b,
                        config.q_c,
                        config.q_ab,
                        config.constant,
                    ]) {
                        region.assign_fixed(
                            || "",
                            column,
                            1,
                            || Value::known(Fq::from(idx as u64)),
                        )?;
                    }

                    let a = region.assign_advice(|| "", config.a, 2, || Value::known(Fq::ONE))?;
                    a.copy_advice(|| "", &mut region, config.b, 3)?;
                    a.copy_advice(|| "", &mut region, config.c, 4)?;
                    region.assign_advice(|| "", config.a, 5, || Value::known(Fq::ZERO))?;

                    // Assign instances. We are just forcing the number of instances to be
                    // determined by the variable `NB_PUBLIC_INPUTS`.
                    for i in 0..NB_PUBLIC_INPUTS {
                        let _ = region.assign_advice_from_instance(
                            || "",
                            config.instance,
                            i,
                            config.a,
                            0,
                        )?;
                    }
                    Ok(())
                },
            )
        }
    }

    #[test]
    fn cost_model() {
        let k = 9;
        let mut random_byte = [0u8; 1];
        OsRng::fill_bytes(&mut OsRng, &mut random_byte);
        let circuit = StandardPlonk::<1>(Fq::from(random_byte[0] as u64));

        let params = ParamsKZG::<Bls12>::unsafe_setup(k, OsRng);
        let vk = keygen_vk_with_k::<_, KZGCommitmentScheme<Bls12>, _>(&params, &circuit, k)
            .expect("vk should not fail");
        let pk = keygen_pk(vk, &circuit).expect("pk should not fail");

        let instances: &[&[Fq]] = &[&[circuit.0]];
        let mut transcript = CircuitTranscript::<State>::init();

        create_proof::<Fq, KZGCommitmentScheme<Bls12>, _, _>(
            &params,
            &pk,
            std::slice::from_ref(&circuit),
            #[cfg(feature = "committed-instances")]
            0,
            &[instances],
            &mut transcript,
            OsRng,
        )
        .expect("proof generation should not fail");

        let proof = transcript.finalize();

        assert_eq!(circuit_model::<_, 48, 32>(&circuit).size, proof.len());
    }

    #[test]
    fn check_correct_computation_k() {
        let mut random_byte = [0u8; 1];
        OsRng::fill_bytes(&mut OsRng, &mut random_byte);

        macro_rules! test_nb_pi {
            ($($nb_pi:expr),*) => {
                $(
                    {
                        const NB_PI: usize = $nb_pi;
                        let circuit = StandardPlonk::<NB_PI>(Fq::from(random_byte[0] as u64));
                        let cost_model = cost_model_options(&circuit);

                        // nb of unusable rows for this circuit is 6.
                        let pi_k = (NB_PI + 6).next_power_of_two().ilog2();
                        assert_eq!(cost_model.min_k, max(9, pi_k));
                    }
                )*
            };
        }

        test_nb_pi!(1, 10, 100, 1017, 1018, 1019, 1020);
    }
}
