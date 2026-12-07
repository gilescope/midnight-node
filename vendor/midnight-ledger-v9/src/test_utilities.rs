// This file is part of midnight-ledger.
// Copyright (C) Midnight Foundation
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

use crate::construct::ContractCallPrototype;
use crate::dust::{
    DustActions, DustLocalState, DustOutput, DustPublicKey, DustRegistration, DustResolver,
    DustSecretKey,
};
use crate::error::{MalformedTransaction, SystemTransactionError, TransactionProvingError};
use crate::events::Event;
pub use crate::prove::Resolver;
use crate::semantics::{TransactionContext, TransactionResult};
use crate::structure::{
    BindingKind, ClaimKind, ClaimRewardsTransaction, ContractDeploy, Intent, LedgerParameters,
    LedgerState, MaintenanceUpdate, OutputInstructionUnshielded, PedersenDowngradeable, ProofKind,
    ProofPreimageMarker, SignatureKind, SystemTransaction, Transaction, UnshieldedOffer, Utxo,
    UtxoOutput,
};
#[cfg(feature = "proving")]
use crate::structure::{INITIAL_LIMITS, SPECKS_PER_DUST};
use crate::structure::{INITIAL_PARAMETERS, Signature, SigningKey};
#[cfg(feature = "proving")]
use crate::structure::{ProofMarker, ProofPreimageVersioned, ProofVersioned};
use crate::verify::WellFormedStrictness;
use base_crypto::cost_model::{FixedPoint, NormalizedCost};
use base_crypto::data_provider::{self, MidnightDataProvider};
use base_crypto::rng::SplittableRng;
use base_crypto::time::{Duration, Timestamp};
use coin_structure::coin::{
    Info as CoinInfo, NIGHT, ShieldedTokenType, TokenType, UnshieldedTokenType, UserAddress,
};
use derive_where::derive_where;
use lazy_static::lazy_static;
use onchain_runtime::context::BlockContext;
#[cfg(feature = "proving")]
use onchain_runtime::cost_model::INITIAL_COST_MODEL;
use onchain_runtime::state::ContractOperation;
use rand::{CryptoRng, Rng, seq::SliceRandom};
#[cfg(feature = "proving")]
use reqwest::Client;
use serialize::{Serializable, Tagged};
#[cfg(feature = "proving")]
use serialize::{tagged_deserialize, tagged_serialize, peek_tag};
use std::collections::VecDeque;
use std::env;
use std::io;
use storage::Storable;
use storage::arena::{ArenaHash, Sp};
use storage::db::DB;
use storage::storage::{HashMap, HashSet, default_storage};
#[cfg(feature = "proving")]
use transient_crypto::commitment::PureGeneratorPedersen;
use transient_crypto::commitment::{Pedersen, PedersenRandomness};
#[cfg(feature = "proving")]
use transient_crypto::curve::Fr;
use transient_crypto::proofs::KeyLocation;
#[cfg(feature = "proving")]
use transient_crypto::proofs::{ProverKey, ProvingProvider, Resolver as ResolverT, WrappedIr};
#[cfg(feature = "proving")]
use zkir_v2::{IrSource, LocalProvingProvider};
use zswap::keys::SecretKeys;
use zswap::local::State as ZswapLocalState;
use zswap::prove::ZswapResolver;
use zswap::{Delta, Offer as ZswapOffer, Output as ZswapOutput};

#[cfg(feature = "proving")]
pub type Pk = ProverKey<IrSource>;
#[cfg(not(feature = "proving"))]
pub type Pk = ();

#[cfg(feature = "proving")]
pub type Tx<S, D> = Transaction<S, ProofMarker, PedersenRandomness, D>;
#[cfg(not(any(feature = "proving")))]
pub type Tx<S, D> = Transaction<S, (), Pedersen, D>;

#[cfg(feature = "proving")]
pub type TxBound<S, D> = Transaction<S, ProofMarker, PureGeneratorPedersen, D>;
#[cfg(not(any(feature = "proving")))]
pub type TxBound<S, D> = Transaction<S, (), Pedersen, D>;

lazy_static! {
    pub static ref PUBLIC_PARAMS: ZswapResolver = ZswapResolver(
        MidnightDataProvider::new(
            data_provider::FetchMode::OnDemand,
            data_provider::OutputMode::Log,
            zswap::ZSWAP_EXPECTED_FILES.to_owned(),
        )
        .unwrap()
    );
}

#[non_exhaustive]
#[derive(PartialEq, Eq, Clone)]
pub enum TestProcessingMode {
    Regular,
    /// Disables some processing around UTXO and Dust processing that may, due to tracking local
    /// state, lead to non-linear transaction processing. Primarily for use during setup of large
    /// test states, and not 'normal' tests.
    ForceConstantTime,
}

#[derive_where(Clone)]
pub struct TestState<D: DB> {
    pub ledger: LedgerState<D>,
    pub zswap: ZswapLocalState<D>,
    pub utxos: HashSet<Utxo, D>,
    pub dust: DustLocalState<D>,
    pub events: Vec<Event<D>>,

    pub time: Timestamp,

    pub zswap_keys: SecretKeys,
    pub night_key: SigningKey,
    pub dust_key: DustSecretKey,

    pub mode: TestProcessingMode,
    pub past_state_window: VecDeque<ArenaHash<D::Hasher>>,
    pub past_state_window_len: usize,
    pub debug_print: bool,
}

impl<D: DB> TestState<D> {
    pub fn new(rng: &mut (impl Rng + CryptoRng)) -> Self {
        TestState {
            ledger: LedgerState::new("local-test"),
            zswap: ZswapLocalState::new(),
            utxos: HashSet::new(),
            dust: DustLocalState::new(INITIAL_PARAMETERS.dust),
            events: Vec::new(),

            time: Timestamp::from_secs(0),

            zswap_keys: SecretKeys::from_rng_seed(&mut *rng),
            night_key: SigningKey::Schnorr(base_crypto::schnorr::SigningKey::sample(&mut *rng)),
            dust_key: DustSecretKey::sample(&mut *rng),

            mode: TestProcessingMode::Regular,
            past_state_window: VecDeque::new(),
            past_state_window_len: 20,
            debug_print: false,
        }
    }

    























    pub fn context(&self) -> TransactionContext<D> {
        let block = BlockContext {
            tblock: self.time,
            ..BlockContext::default()
        };
        TransactionContext {
            ref_state: self.ledger.clone(),
            block_context: block,
            whitelist: None,
        }
    }

    pub async fn reward_night(&mut self, rng: &mut (impl CryptoRng + SplittableRng), amount: u128) {
        let amount = u128::max(amount, self.ledger.parameters.min_claimable_rewards());
        let address = UserAddress::from(self.night_key.verifying_key());

        // Distribute reserve
        let sys_tx_distribute = SystemTransaction::DistributeReserve { amount };

        let (ledger, _) = self
            .ledger
            .apply_system_tx(&sys_tx_distribute, self.time)
            .unwrap();

        self.ledger = ledger;

        // Rewards
        let sys_tx_rewards = SystemTransaction::DistributeNight(
            ClaimKind::Reward,
            vec![OutputInstructionUnshielded {
                amount,
                target_address: address,
                nonce: rng.r#gen(),
            }],
        );

        let new_ledger = self
            .ledger
            .apply_system_tx(&sys_tx_rewards, self.time)
            .unwrap()
            .0;

        self.ledger = new_ledger;

        let nonce = rng.r#gen();
        let tx = tx_prove(
            rng.split(),
            &Transaction::<(), _, _, _>::ClaimRewards(ClaimRewardsTransaction {
                network_id: "local-test".into(),
                value: amount,
                owner: self.night_key.verifying_key(),
                nonce,
                signature: (),
                kind: ClaimKind::Reward,
            }),
            &test_resolver(""),
        )
        .await
        .unwrap();
        let strictness = WellFormedStrictness::default();
        self.assert_apply(&tx, strictness);
    }

    





























    









































    pub fn fast_forward(&mut self, dur: Duration) {
        assert!(dur.as_seconds() > 0);
        self.time += dur;
        self.ledger = self
            .ledger
            .post_block_update(
                self.time,
                NormalizedCost::ZERO,
                FixedPoint::from_u64_div(1, 2),
            )
            .unwrap();
        if self.mode != TestProcessingMode::ForceConstantTime {
            self.dust = self.dust.process_ttls(self.time);
        }
    }

    pub fn step(&mut self) {
        self.fast_forward(Duration::from_secs(10))
    }

    fn dust_generation_register(&mut self, rng: &mut (impl Rng + CryptoRng)) {
        let reg: DustRegistration<(), D> = DustRegistration {
            allow_fee_payment: 0,
            dust_address: Some(Sp::new(DustPublicKey::from(self.dust_key.clone()))),
            night_key: self.night_key.verifying_key(),
            signature: None,
        };
        let actions = DustActions {
            spends: vec![].into(),
            registrations: vec![reg].into(),
            ctime: self.time,
        };
        let mut intent = Intent::empty(rng, self.time);
        intent.dust_actions = Some(Sp::new(actions));
        let tx = Transaction::from_intents("local-test", HashMap::new().insert(1, intent));
        let strictness = WellFormedStrictness {
            enforce_balancing: false,
            verify_signatures: false,
            ..WellFormedStrictness::default()
        };
        self.assert_apply(&tx, strictness);
    }

    pub async fn give_fee_token(
        &mut self,
        rng: &mut (impl CryptoRng + SplittableRng),
        utxos: usize,
    ) {
        use crate::structure::STARS_PER_NIGHT;

        self.dust_generation_register(rng);
        for _ in 0..utxos {
            self.reward_night(rng, 5 * STARS_PER_NIGHT).await
        }
        self.fast_forward(self.ledger.parameters.dust.time_to_cap());
    }

    pub fn apply_system_tx(
        &mut self,
        tx: &SystemTransaction,
    ) -> Result<(), SystemTransactionError> {
        use crate::semantics::ZswapLocalStateExt;

        let res = self.ledger.apply_system_tx(tx, self.time)?;
        let (res, events) = res;
        // Reapply to test determinism
        let cmp = self.ledger.apply_system_tx(tx, self.time)?.0;
        assert_eq!(res.state_hash(), cmp.state_hash());
        self.ledger = res;
        self.zswap = self
            .zswap
            .replay_events(&self.zswap_keys, events.iter())
            .expect("just applied transaction should replay");
        self.dust = self
            .dust
            .replay_events(&self.dust_key, events.iter())
            .expect("just applied transaction should replay");
        let pk = UserAddress::from(self.night_key.verifying_key());
        let utxo_iter = self
            .ledger
            .utxo
            .utxos
            .iter()
            .map(|kv| (*kv.0).clone())
            .filter(|utxo| utxo.owner == pk);

        self.utxos = match self.mode {
            TestProcessingMode::ForceConstantTime => utxo_iter.take(10).collect(),
            _ => utxo_iter.collect(),
        };
        self.step();
        Ok(())
    }

    pub fn apply<
        S: SignatureKind<D>,
        P: ProofKind<D>,
        B: PedersenDowngradeable<D> + Serializable + Storable<D> + BindingKind<S, P, D> + Tagged,
    >(
        &mut self,
        tx: &Transaction<S, P, B, D>,
        strictness: WellFormedStrictness,
    ) -> Result<TransactionResult<D>, MalformedTransaction<D>> {
        use crate::semantics::ZswapLocalStateExt;

        let context = self.context();
        let vtx = tx.well_formed(&self.ledger, strictness, self.time)?;
        let (new_st, result) = self.ledger.apply(&vtx, &context);
        // Reapply to test determinism
        let cmp = self.ledger.apply(&vtx, &context).0;
        assert_eq!(new_st.state_hash(), cmp.state_hash());
        self.ledger = new_st;
        self.zswap = self
            .zswap
            .replay_events(&self.zswap_keys, result.events())
            .expect("just applied transaction should replay");
        self.dust = self
            .dust
            .replay_events(&self.dust_key, result.events())
            .expect("just applied transaction should replay");
        let pk = UserAddress::from(self.night_key.verifying_key());
        let utxo_iter = self
            .ledger
            .utxo
            .utxos
            .iter()
            .map(|kv| (*kv.0).clone())
            .filter(|utxo| utxo.owner == pk);

        self.utxos = match self.mode {
            TestProcessingMode::ForceConstantTime => utxo_iter.take(10).collect(),
            _ => utxo_iter.collect(),
        };
        self.step();
        Ok(result)
    }

    pub fn assert_apply<
        S: SignatureKind<D>,
        P: ProofKind<D>,
        B: PedersenDowngradeable<D> + Serializable + Storable<D> + BindingKind<S, P, D> + Tagged,
    >(
        &mut self,
        tx: &Transaction<S, P, B, D>,
        strictness: WellFormedStrictness,
    ) {
        if self.debug_print {
            dbg!(tx.cost_with_state(&self.ledger.parameters, &self.ledger, false)).ok();
            dbg!(tx.validation_cost(&self.ledger.parameters.cost_model));
            dbg!(tx.application_cost(&self.ledger.parameters)).ok();
            dbg!(
                tx.cost_with_state(&self.ledger.parameters, &self.ledger, false)
                    .ok()
                    .and_then(|cost| cost.normalize(self.ledger.parameters.limits.block_limits))
            );
            dbg!(&tx.erase_proofs());
        }
        let res = self
            .apply(tx, strictness)
            .expect("transaction should be well-formed");
        let success = matches!(res, TransactionResult::Success(..));
        if !success {
            panic!("transaction application failure: {res:?}");
        }
    }

    

































































































































































}

























pub fn test_resolver(test_name: &'static str) -> Resolver {
    use transient_crypto::proofs::ProvingKeyMaterial;

    let test_dir = env::var("MIDNIGHT_LEDGER_TEST_STATIC_DIR")
        .expect("MIDNIGHT_LEDGER_TEST_STATIC_DIR should be set as env variable");

    Resolver::new(
        PUBLIC_PARAMS.clone(),
        DustResolver(
            MidnightDataProvider::new(
                data_provider::FetchMode::OnDemand,
                data_provider::OutputMode::Log,
                crate::dust::DUST_EXPECTED_FILES.to_owned(),
            )
            .unwrap(),
        ),
        Box::new(move |KeyLocation(loc)| {
            let sync_block = || {
                let read_file = |dir, ext| {
                    let path = format!("{test_dir}/{test_name}/{dir}/{loc}.{ext}");
                    let res = std::fs::read(path);
                    match res {
                        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
                        Err(e) => Err(e),
                        Ok(v) => Ok(Some(v)),
                    }
                };
                let Some(prover_key) = read_file("keys", "prover")? else {
                    return Ok(None);
                };
                let Some(verifier_key) = read_file("keys", "verifier")? else {
                    return Ok(None);
                };
                let Some(ir_source) = read_file("zkir", "bzkir")? else {
                    return Ok(None);
                };
                Ok(Some(ProvingKeyMaterial {
                    prover_key,
                    verifier_key,
                    ir_source,
                }))
            };
            let res = sync_block();
            Box::pin(std::future::ready(res))
        }),
    )
}

#[derive(Debug)]
pub enum ClientProvingError<D: DB> {
    Io(io::Error),
    Local(TransactionProvingError<D>),
    Reqwest(reqwest::Error),
}




















#[cfg(feature = "proving")]
struct CombinedProofProvider<'a, R: Rng + CryptoRng + SplittableRng> {
    rng: R,
    zkir_v2: LocalProvingProvider<'a, R, Resolver, Resolver>,
    resolver: &'a Resolver,
}

#[cfg(feature = "proving")]
impl<'a, R: Rng + CryptoRng + SplittableRng> ProvingProvider for CombinedProofProvider<'a, R> {
    async fn check(
        &self,
        preimage: &transient_crypto::proofs::ProofPreimage,
    ) -> Result<Vec<Option<usize>>, anyhow::Error> {
        let key_material = self
            .resolver()
            .resolve_key(preimage.key_location.clone())
            .await?
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "could not resolve key location: {}",
                    preimage.key_location.0
                )
            })?;
        let tag = peek_tag(&mut std::io::Cursor::new(&key_material.ir_source))?;
        match tag.as_str() {
            "ir-source[v2]" | "ir-source[v2-generic]" => self.zkir_v2.check(preimage).await,
            "ir-source[v3-generic]" => {
                let ir_v3: zkir_v3::IrSource =
                    tagged_deserialize(&mut &key_material.ir_source[..])?;
                preimage.check(&ir_v3)
            }
            _ => Err(anyhow::anyhow!("Unknown ZKIR tag: '{tag}'")),
        }
    }
    async fn prove(
        self,
        preimage: &transient_crypto::proofs::ProofPreimage,
        overwrite_binding_input: Option<Fr>,
    ) -> Result<transient_crypto::proofs::Proof, anyhow::Error> {
        let key_material = self
            .resolver()
            .resolve_key(preimage.key_location.clone())
            .await?
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "could not resolve key location: {}",
                    preimage.key_location.0
                )
            })?;
        let tag = peek_tag(&mut std::io::Cursor::new(&key_material.ir_source))?;
        match tag.as_str() {
            "ir-source[v2]" | "ir-source[v2-generic]" => {
                self.zkir_v2.prove(preimage, overwrite_binding_input).await
            }
            "ir-source[v3-generic]" => {
                let mut preimage = preimage.clone();
                if let Some(binding_input) = overwrite_binding_input {
                    preimage.binding_input = binding_input;
                }
                preimage
                    .prove::<zkir_v3::IrSource>(self.rng, self.resolver, self.resolver)
                    .await
                    .map(|(proof, _)| proof)
            }
            _ => Err(anyhow::anyhow!("Unknown ZKIR tag: '{tag}'")),
        }
    }
    fn split(&mut self) -> Self {
        CombinedProofProvider {
            rng: self.rng.split(),
            zkir_v2: self.zkir_v2.split(),
            resolver: self.resolver,
        }
    }
    fn resolver(&self) -> &impl ResolverT {
        self.resolver
    }
}

pub async fn tx_prove<S: SignatureKind<D> + Tagged, R: Rng + CryptoRng + SplittableRng, D: DB>(
    #[cfg_attr(feature = "proving", allow(unused_mut))] mut _rng: R,
    tx: &Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    #[cfg_attr(not(feature = "proving"), allow(unused_variables))] resolver: &Resolver,
) -> Result<Tx<S, D>, ClientProvingError<D>> {
    #[cfg(feature = "proving")]
    {
        if let Ok(addr) = env::var("MIDNIGHT_PROOF_SERVER") {
            let provider = ProofServerProvider {
                base_url: addr,
                resolver,
            };
            tx.prove(provider, &INITIAL_COST_MODEL)
                .await
                .map_err(ClientProvingError::Local)
        } else {
            let provider = CombinedProofProvider {
                rng: _rng.split(),
                zkir_v2: LocalProvingProvider {
                    rng: _rng.split(),
                    params: resolver,
                    resolver,
                },
                resolver,
            };
            // Duplication because ProvingProvider isn't dyn-compatible :(
            let proven = tx
                .prove(provider, &INITIAL_COST_MODEL)
                .await
                .map_err(ClientProvingError::Local)?;
            // Test mocked proofs while we're here
            let mocked = tx.mock_prove();
            // Mocked proof should succeed iff there are no contract calls
            assert_eq!(mocked.is_ok(), tx.calls().next().is_none());
            // If it does, the fees associated with the mocked proof should
            // match the real one.
            if let Ok(mocked) = tx.mock_prove() {
                let allowed_error_margin: u128 = base_crypto::cost_model::SyntheticCost {
                    block_usage: 5,
                    ..Default::default()
                }
                .normalize(INITIAL_LIMITS.block_limits)
                .map(|norm| {
                    INITIAL_PARAMETERS
                        .fee_prices
                        .overall_cost(&norm)
                        .into_atomic_units(SPECKS_PER_DUST)
                })
                .unwrap_or(u128::MAX);
                let mocked_fees = mocked.fees(&INITIAL_PARAMETERS, false);
                let real_fees = proven.seal(_rng.split()).fees(&INITIAL_PARAMETERS, false);
                if let (Ok(real_fees), Ok(mocked_fees)) = (real_fees, mocked_fees) {
                    assert!(real_fees <= mocked_fees);
                    assert!(mocked_fees <= real_fees + allowed_error_margin);
                }
            }
            Ok(proven)
        }
    }
    #[cfg(not(feature = "proving"))]
    Ok(tx.erase_proofs())
}

#[cfg(feature = "proving")]
#[derive(Clone)]
pub struct ProofServerProvider<'a> {
    pub base_url: String,
    pub resolver: &'a Resolver,
}

#[cfg(feature = "proving")]
impl ProofServerProvider<'_> {
    fn is_builtin_key(loc: &KeyLocation) -> bool {
        [
            "midnight/zswap/spend",
            "midnight/zswap/output",
            "midnight/zswap/sign",
            "midnight/dust/spend",
        ]
        .contains(&loc.0.as_ref())
    }
    pub async fn check_request_body(
        &self,
        preimage: &ProofPreimageVersioned,
    ) -> Result<Vec<u8>, anyhow::Error> {
        let ir = if Self::is_builtin_key(preimage.key_location()) {
            None
        } else {
            let data = self
                .resolver
                .resolve_key(preimage.key_location().clone())
                .await?
                .ok_or_else(|| {
                    anyhow::anyhow!("failed to find key '{}'", preimage.key_location().0)
                })?;
            Some(WrappedIr(data.ir_source))
        };
        let mut res = Vec::new();
        tagged_serialize(&(preimage.clone(), ir), &mut res)?;
        Ok(res)
    }

    pub async fn proving_request_body(
        &self,
        preimage: &ProofPreimageVersioned,
        overwrite_binding_input: Option<Fr>,
    ) -> Result<Vec<u8>, anyhow::Error> {
        let data = if Self::is_builtin_key(preimage.key_location()) {
            None
        } else {
            self.resolver
                .resolve_key(preimage.key_location().clone())
                .await?
        };
        let mut res = Vec::new();
        tagged_serialize(&(preimage.clone(), data, overwrite_binding_input), &mut res)?;
        Ok(res)
    }
}

#[cfg(feature = "proving")]
impl ProvingProvider for ProofServerProvider<'_> {
    async fn check(
        &self,
        preimage: &transient_crypto::proofs::ProofPreimage,
    ) -> Result<Vec<Option<usize>>, anyhow::Error> {
        let ser = self
            .check_request_body(&ProofPreimageVersioned::V2(std::sync::Arc::new(
                preimage.clone(),
            )))
            .await?;
        println!("    Check request: {} bytes", ser.len());
        let resp = Client::new()
            .post(format!("{}/check", self.base_url))
            .body(ser)
            .send()
            .await?;
        if resp.status().is_success() {
            let bytes = resp.bytes().await?;
            println!("    Check response: {} bytes", bytes.len());
            let res: Vec<Option<u64>> = tagged_deserialize(&mut bytes.to_vec().as_slice())?;
            Ok(res.into_iter().map(|i| i.map(|i| i as usize)).collect())
        } else {
            anyhow::bail!(
                "proving server error: {}",
                resp.text().await.expect("error retrieving error")
            )
        }
    }
    async fn prove(
        self,
        preimage: &transient_crypto::proofs::ProofPreimage,
        overwrite_binding_input: Option<transient_crypto::curve::Fr>,
    ) -> Result<transient_crypto::proofs::Proof, anyhow::Error> {
        let ser = self
            .proving_request_body(
                &ProofPreimageVersioned::V2(std::sync::Arc::new(preimage.clone())),
                overwrite_binding_input,
            )
            .await?;
        println!("    Proving request: {} bytes", ser.len());
        let resp = Client::new()
            .post(format!("{}/prove", self.base_url))
            .body(ser)
            .send()
            .await?;
        if resp.status().is_success() {
            let bytes = resp.bytes().await?;
            println!("    Proving response: {} bytes", bytes.len());
            let proof: ProofVersioned = tagged_deserialize(&mut bytes.to_vec().as_slice())?;
            match proof {
                ProofVersioned::V2(proof) | ProofVersioned::V3(proof) => Ok(proof),
            }
        } else {
            anyhow::bail!(
                "proving server error: {}",
                resp.text().await.expect("error retrieving error")
            )
        }
    }
    fn split(&mut self) -> Self {
        self.clone()
    }
    fn resolver(&self) -> &impl ResolverT {
        self.resolver
    }
}






























pub trait ProofKindExt<B: Storable<D>, D: DB>: ProofKind<D> {
    // Allowed as this is testing-only API
    #[allow(async_fn_in_trait)]
    async fn from_unproven<S: SignatureKind<D> + Tagged>(
        rng: impl CryptoRng + SplittableRng,
        resolver: &Resolver,
        tx: Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    ) -> Transaction<S, Self, B, D>;
    fn mock_from_unproven<S: SignatureKind<D> + Tagged>(
        tx: Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    ) -> Transaction<S, Self, B, D>;
}

impl<D: DB> ProofKindExt<PedersenRandomness, D> for ProofPreimageMarker {
    async fn from_unproven<S: SignatureKind<D> + Tagged>(
        _rng: impl CryptoRng + SplittableRng,
        _resolver: &Resolver,
        tx: Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    ) -> Transaction<S, Self, PedersenRandomness, D> {
        tx
    }
    fn mock_from_unproven<S: SignatureKind<D> + Tagged>(
        tx: Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    ) -> Transaction<S, Self, PedersenRandomness, D> {
        tx
    }
}

impl<D: DB> ProofKindExt<Pedersen, D> for () {
    async fn from_unproven<S: SignatureKind<D> + Tagged>(
        mut _rng: impl CryptoRng + SplittableRng,
        _resolver: &Resolver,
        tx: Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    ) -> Transaction<S, Self, Pedersen, D> {
        tx.erase_proofs()
    }
    fn mock_from_unproven<S: SignatureKind<D> + Tagged>(
        tx: Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    ) -> Transaction<S, Self, Pedersen, D> {
        tx.erase_proofs()
    }
}

#[cfg(feature = "proving")]
impl<D: DB> ProofKindExt<PureGeneratorPedersen, D> for ProofMarker {
    async fn from_unproven<S: SignatureKind<D> + Tagged>(
        mut rng: impl CryptoRng + SplittableRng,
        resolver: &Resolver,
        tx: Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    ) -> Transaction<S, Self, PureGeneratorPedersen, D> {
        tx_prove(rng.split(), &tx, resolver)
            .await
            .unwrap()
            .seal(rng)
    }
    fn mock_from_unproven<S: SignatureKind<D> + Tagged>(
        tx: Transaction<S, ProofPreimageMarker, PedersenRandomness, D>,
    ) -> Transaction<S, Self, PureGeneratorPedersen, D> {
        tx.mock_prove().unwrap()
    }
}










































































































































