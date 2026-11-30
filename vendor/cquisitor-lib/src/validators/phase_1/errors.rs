use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;
use std::collections::HashMap;
use std::collections::HashSet;

use crate::common::TxInput;
use crate::validators::common::ProtocolVersion;

use crate::validators::common::{FeeDecomposition, LocalCredential as Credential, GovernanceActionId, Voter};
use crate::validators::phase_1::hints::get_error_hint;
use crate::validators::phase_1::hints::get_warning_hint;
use crate::validators::value::Value;

#[derive(Serialize, Deserialize, JsonSchema, Debug, Clone)]
pub struct ValidationPhase1Error {
    pub error: Phase1Error,
    pub error_message: String,
    pub locations: Vec<String>,
    pub hint: Option<String>,
}

impl ValidationPhase1Error {
    pub fn new(error: Phase1Error, location: String) -> Self { unreachable!() 








}

    pub fn new_with_locations(error: Phase1Error, locations: &[String]) -> Self { unreachable!() 








}
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
pub struct ValidationPhase1Warning {
    pub warning: Phase1Warning,
    pub locations: Vec<String>,
    pub hint: Option<String>,
}

impl ValidationPhase1Warning {
    pub fn new(warning: Phase1Warning, location: String) -> Self { unreachable!() 






}
}

/// Phase 1 validation errors
#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone)]
pub enum Phase1Error {
    /// The transaction references one or more input UTxOs that do not exist or have already been spent
    BadInputsUTxO {
        /// The invalid input UTxO
        invalid_input: TxInput,
    },
    /// The transaction's validity interval is not satisfied by the current slot
    OutsideValidityIntervalUTxO {
        current_slot: u64,
        interval_start: u64,
        interval_end: u64,
    },
    /// The transaction's size in bytes exceeds the protocol's maximum allowed size
    MaxTxSizeUTxO { actual_size: u64, max_size: u64 },
    /// The transaction has an empty input set
    InputSetEmptyUTxO,
    /// The transaction fee is below the minimum required
    FeeTooSmallUTxO { 
        actual_fee: u64,
        min_fee: u64,
        fee_decomposition: FeeDecomposition,
    },
    /// The transaction fails the value conservation check
    ValueNotConservedUTxO {
        input_sum: Value,
        output_sum: Value,
        difference: Value,
    },
    /// One or more output addresses have a network ID that does not match the chain's network
    WrongNetwork { wrong_addresses: HashSet<String> },
    /// One or more withdrawal reward accounts have a network ID that doesn't match the expected network
    WrongNetworkWithdrawal { wrong_addresses: HashSet<String> },
    /// The network ID specified in the transaction body is incorrect
    WrongNetworkInTxBody {
        actual_network: u8,
        expected_network: u8,
    },
    /// One or more transaction outputs contain less than the minimum required amount of Ada
    OutputTooSmallUTxO {
        output_amount: i128,
        min_amount: i128,
    },
    /// The collateral return is too small
    CollateralReturnTooSmall {
        output_amount: i128,
        min_amount: i128,
    },
    /// A transaction output to a Byron-era address has attributes that are too large
    OutputBootAddrAttrsTooBig {
        output: serde_json::Value,
        actual_size: u64,
        max_size: u64,
    },
    /// One or more transaction outputs are too large in size
    OutputsValueTooBig {
        actual_size: u32,
        max_size: u32,
    },
    /// The transaction's collateral inputs do not cover the required collateral amount
    InsufficientCollateral {
        total_collateral: i128,
        required_collateral: i128,
    },
    /// The total execution units requested by the transaction's Plutus scripts exceed the allowed maximum
    ExUnitsTooBigUTxO { 
        actual_memory_units: u64,
        actual_steps_units: u64,
        max_memory_units: u64,
        max_steps_units: u64,
    },
    /// The collateral inputs contain non-ADA assets
    CalculatedCollateralContainsNonAdaAssets,
    /// The collateral input contains non-ADA assets
    CollateralInputContainsNonAdaAssets { collateral_input: String },
    /// The collateral inputs are locked by a script
    CollateralIsLockedByScript { invalid_collateral: String },
    /// The number of collateral inputs exceeds the maximum allowed
    TooManyCollateralInputs { actual_count: u32, max_count: u32 },
    /// The transaction marked as requiring script execution has no collateral inputs
    NoCollateralInputs,
    /// The total collateral amount declared does not match the sum of the provided collateral inputs
    IncorrectTotalCollateralField {
        declared_total: i128,
        actual_sum: i128,
    },
    /// Invalid signature
    InvalidSignature {
        invalid_signature: String,
    },
    /// Extraneous signature
    ExtraneousSignature {
        extraneous_signature: String,
    },
    /// Native script is unsuccessful
    NativeScriptIsUnsuccessful {
        native_script_hash: String,
    },
    /// Plutus script is unsuccessful
    PlutusScriptIsUnsuccessful {
        plutus_script_hash: String,
    },
    /// The transaction is missing required verification key witnesses
    MissingVKeyWitnesses { missing_key_hash: String },
    /// A needed script is not provided
    MissingScriptWitnesses {
        missing_script_hash: String,
    },
    /// A required redeemer is not provided
    MissingRedeemer {
        tag: String,
        index: u32,
    },
    /// The transaction body indicated a metadata hash, but the actual metadata was not included
    MissingTxBodyMetadataHash,
    /// The transaction includes metadata, but the transaction body's metadata hash field is absent
    MissingTxMetadata,
    /// The metadata hash in the transaction body does not match the hash of the actual metadata
    ConflictingMetadataHash {
        expected_hash: String,
        actual_hash: String,
    },
    /// The metadata payload is invalid
    InvalidMetadata { message: String },
    /// The transaction supplied script witnesses that are not needed
    ExtraneousScriptWitnesses { extraneous_script: String },
    /// A stake registration certificate attempted to register an already registered stake key
    StakeAlreadyRegistered { reward_address: String },
    /// A stake key deregistration or delegation was attempted for an unregistered stake key
    StakeNotRegistered { reward_address: String },
    /// A stake key deregistration attempted while reward account still has unwithdrawn rewards
    StakeNonZeroAccountBalance {
        reward_address: String,
        remaining_balance: u64,
    },
    /// A withdrawal attempted from a non-existent reward account
    RewardAccountNotExisting { reward_address: String },
    /// Wrong requested withdrawal amount
    WrongRequestedWithdrawalAmount {
        expected_amount: i128,
        requested_amount: i128,
        reward_address: String,
    },
    /// A stake pool retirement or update attempted for a non-existent pool
    StakePoolNotRegistered { pool_id: String },
    /// The epoch specified for a stake pool's retirement is invalid
    WrongRetirementEpoch {
        specified_epoch: u64,
        current_epoch: u64,
        min_epoch: u64,
        max_epoch: u64,
    },
    /// A stake pool's cost parameter is below the minimum fixed fee
    StakePoolCostTooLow { specified_cost: u64, min_cost: u64 },
    /// An MIR certificate attempted to withdraw more than available
    InsufficientFundsForMir {
        requested_amount: u64,
        available_amount: u64,
    },
    /// Constitutional Committee vote by non-elected member
    InvalidCommitteeVote { voter: serde_json::Value, message: String },
    /// DRep registration deposit mismatch
    DRepIncorrectDeposit {
        supplied_deposit: i128,
        required_deposit: i128,
    },
    /// DRep deregistration refund mismatch
    DRepDeregistrationWrongRefund {
        supplied_refund: i128,
        required_refund: i128,
    },
    /// Stake registration deposit mismatch
    StakeRegistrationWrongDeposit {
        supplied_deposit: i128,
        required_deposit: i128,
    },
    /// Stake deregistration refund mismatch
    StakeDeregistrationWrongRefund {
        supplied_refund: i128,
        required_refund: i128,
    },
    /// Pool registration deposit mismatch
    PoolRegistrationWrongDeposit {
        supplied_deposit: i128,
        required_deposit: i128,
    },
    /// Committee member has previously resigned
    CommitteeHasPreviouslyResigned { committee_credential: Credential },
    /// Treasury value mismatch
    TreasuryValueMismatch {
        declared_value: u64,
        actual_value: u64,
    },
    /// Reference scripts size too big
    RefScriptsSizeTooBig { actual_size: u64, max_size: u64 },
    /// Withdrawal from stake credential not delegated to DRep
    WithdrawalNotAllowedBecauseNotDelegatedToDRep { reward_address: String },
    /// The transaction attempts to reference or update a committee cold credential that is not recognized
    CommitteeIsUnknown {
        /// The committee key hash
        committee_key_hash: Credential,
    },
    /// Governance actions referenced in the transaction do not exist
    GovActionsDoNotExist {
        /// The list of invalid governance action IDs
        invalid_action_ids: Vec<GovernanceActionId>,
    },
    /// The proposal is malformed (e.g. invalid parameter updates)
    MalformedProposal {
        /// The invalid governance action
        gov_action: GovernanceActionId,
    },
    /// Network ID mismatch in proposal procedure
    ProposalProcedureNetworkIdMismatch {
        /// The reward account
        reward_account: String,
        /// The expected network ID
        expected_network: u8,
    },
    /// Network ID mismatch in treasury withdrawals
    TreasuryWithdrawalsNetworkIdMismatch {
        /// The set of mismatched reward accounts
        mismatched_account: String,
        /// The expected network ID
        expected_network: u8,
    },
    /// The proposal deposit amount is incorrect
    VotingProposalIncorrectDeposit {
        /// The supplied deposit amount
        supplied_deposit: i128,
        /// The required deposit amount
        required_deposit: i128,
        proposal_index: u32,
    },
    /// Voters are not allowed to vote on certain governance actions
    DisallowedVoters {
        /// List of disallowed voter and action ID pairs
        disallowed_pairs: Vec<(Voter, GovernanceActionId)>,
    },
    /// Conflicting committee update (same credentials in remove and add sets)
    ConflictingCommitteeUpdate {
        /// The set of conflicting credentials
        conflicting_credentials: Credential,
    },
    /// Committee member expiration epochs are too small
    ExpirationEpochTooSmall {
        /// Map of credentials to their invalid expiration epochs
        invalid_expirations: HashMap<Credential, u64>,
    },
    /// Invalid previous governance action ID in proposal
    InvalidPrevGovActionId {
        /// The invalid proposal
        proposal: serde_json::Value,
    },
    /// Voting attempted on expired governance actions
    VotingOnExpiredGovAction {
        /// The expired governance action
        expired_gov_action: GovernanceActionId,
    },
    /// Protocol version cannot follow previous version
    ProposalCantFollow {
        /// Previous governance action ID
        prev_gov_action_id: Option<GovernanceActionId>,
        /// The supplied protocol version
        supplied_version: ProtocolVersion,
        /// The expected protocol version
        expected_versions: Vec<ProtocolVersion>,
    },
    /// Invalid constitution policy hash
    InvalidConstitutionPolicyHash {
        /// The supplied policy hash
        supplied_hash: Option<String>,
        /// The expected policy hash
        expected_hash: Option<String>,
    },
    /// Referenced voters do not exist in the ledger state
    VoterDoNotExist {
        /// List of non-existent voters
        missing_voter: serde_json::Value,
    },
    /// Treasury withdrawals sum to zero (not allowed)
    ZeroTreasuryWithdrawals {
        /// The governance action with zero withdrawals
        gov_action: GovernanceActionId,
    },
    /// Proposal return account does not exist
    ProposalReturnAccountDoesNotExist {
        /// The invalid return account
        return_account: String,
    },
    /// Treasury withdrawal return accounts do not exist
    TreasuryWithdrawalReturnAccountsDoNotExist {
        /// List of non-existent return accounts
        missing_account: String,
    },
    /// Auxiliary data hash mismatch
    AuxiliaryDataHashMismatch {
        /// The expected auxiliary data hash
        expected_hash: String,
        /// The actual auxiliary data hash
        actual_hash: Option<String>,
    },
    /// Auxiliary data hash is missing
    AuxiliaryDataHashMissing,
    /// Auxiliary data hash is present but not expected
    AuxiliaryDataHashPresentButNotExpected,
    GenesisKeyDelegationCertificateIsNotSupported,
    MoveInstantaneousRewardsCertificateIsNotSupported,
    /// Unknown error
    UnknownError {
        message: String,
    },
    MissingDatum {
        datum_hash: String,
    },
    ExtraneousDatumWitnesses {
        datum_hash: String,
    },
    /// Script data hash mismatch
    ScriptDataHashMismatch {
        /// The expected script data hash
        expected_hash: Option<String>,
        /// The actual script data hash
        provided_hash: Option<String>,
    },
    ReferenceInputOverlapsWithInput {
        input: TxInput,
    },
}

impl Phase1Error {
    pub fn to_string(&self) -> String { unreachable!() 































































































































































































































































































































































































































































}
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
pub enum Phase1Warning {
    FeeIsBiggerThanMinFee {
        actual_fee: u64,
        min_fee: u64,
        fee_decomposition: FeeDecomposition,
    },
    InputsAreNotSorted,
    CollateralIsUnnecessary,
    TotalCollateralIsNotDeclared,
    /// The transaction's collateral input uses a reward address
    InputUsesRewardAddress {
        invalid_input: String,
    },
    /// The transaction's collateral input uses a reward address
    CollateralInputUsesRewardAddress {
        invalid_collateral: String,
    },
    /// Cannot check stake key deregistration refund
    CannotCheckStakeDeregistrationRefund,
    /// Cannot check DRep deregistration refund
    CannotCheckDRepDeregistrationRefund,
    /// Pool already registered
    PoolAlreadyRegistered {
        pool_id: String,
    },
    /// DRep already registered
    DRepAlreadyRegistered {
        drep_id: String,
    },
    /// Committee already authorized
    CommitteeAlreadyAuthorized {
        committee_key: String,
    },
    /// DRep not registered
    DRepNotRegistered {
        cert_index: u32,
    },
    /// Duplicate registration attempt in the same transaction
    DuplicateRegistrationInTx {
        entity_type: String,
        entity_id: String,
        cert_index: u32,
    },
    DuplicateCommitteeColdResignationInTx {  
        committee_credential: Credential,
        cert_index: u32,
    },
    DuplicateCommitteeHotRegistrationInTx {  
        committee_credential: Credential,
        cert_index: u32,
    },
}

impl Phase1Warning {
    pub fn to_string(&self) -> String { unreachable!() 















































}
}
