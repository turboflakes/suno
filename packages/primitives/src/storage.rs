use crate::{
    aura::Deposit,
    babe::Epoch,
    balance::Balance,
    collator::CollatorStatus,
    identity::Identity,
    key::AccountBytes,
    proxy::SupportedProxy,
    session::{CollatorSessionKeys, Keys},
    staking::{Chunk, Era, Nominations, Payee, StakeLedger, StakeOverview, ValidatorPrefs},
    validator::ValidatorStatus,
};
use sp_arithmetic::Permill;
use std::fmt::Debug;
use subxt::{client::OnlineClientAtBlockImpl, tx::TransactionProgress, utils::H256};
use suno_config::CustomConfig;

type Points = u32;
type Amount = u128;

/// Generic data structure for chain responses
#[derive(Debug)]
pub struct Data<T: Debug> {
    pub value: T,
}

impl<T: Debug> Data<T> {
    pub fn new(value: T) -> Self {
        Self { value }
    }
}

/// Authority status data combining account and status
#[derive(Debug)]
pub struct AuthorityStatus {
    pub account: AccountBytes,
    pub status: ValidatorStatus,
}

#[derive(Debug)]
pub struct AuthorityPoints {
    pub account: AccountBytes,
    pub points: Points,
}

/// Stake overview data combining account and overview
#[derive(Debug)]
pub struct StakeOverviewData {
    pub account: AccountBytes,
    pub overview: Option<StakeOverview>,
}

/// Stake ledger data combining account and ledger
#[derive(Debug)]
pub struct StakeLedgerData {
    pub account: AccountBytes,
    pub ledger: Option<StakeLedger>,
}

/// Validator prefs data combining account and prefs
#[derive(Debug)]
pub struct ValidatorPrefsData {
    pub account: AccountBytes,
    pub prefs: Option<ValidatorPrefs>,
}

/// Stake ledger data combining account and ledger
#[derive(Debug)]
pub struct IdentityData {
    pub account: AccountBytes,
    pub identity: Option<Identity>,
}

/// Amount data combining account and amount
#[derive(Debug)]
pub struct AmountData {
    pub account: AccountBytes,
    pub amount: Amount,
}

/// Chunk data combining account and chunk
#[derive(Debug)]
pub struct ChunkData {
    pub account: AccountBytes,
    pub chunk: Chunk,
}

/// Validator payee combining account and payee
#[derive(Debug)]
pub struct ValidatorPayeeData {
    pub account: AccountBytes,
    pub payee: Payee,
}

/// Nominator nominations combining account and the validators nominated, none if the stash
/// is not a nominator
#[derive(Debug)]
pub struct NominationsData {
    pub account: AccountBytes,
    pub nominations: Option<Nominations>,
}

/// Validator keys combining account and session keys
#[derive(Debug)]
pub struct ValidatorKeysData {
    pub account: AccountBytes,
    pub keys: Option<Keys>,
}

/// Stash proxied data combining account and its proxied status
#[derive(Debug)]
pub struct SupportedProxyData {
    pub account: AccountBytes,
    pub proxy_type: SupportedProxy,
    pub proxy_account: Option<AccountBytes>,
}

/// Stash proxies data combining account and its supported proxies
#[derive(Debug)]
pub struct SupportedProxiesData {
    pub account: AccountBytes,
    pub proxy_types: Vec<SupportedProxy>,
}

/// Stash proxied data combining account and its proxied status
#[derive(Debug)]
pub struct BalanceData {
    pub account: AccountBytes,
    pub balance: Balance,
}

/// Last authored block data combining account and block number
#[derive(Debug)]
pub struct LastAuthoredBlockData {
    pub account: AccountBytes,
    pub block: u64,
}

/// Collator keys data combining account and session public keys
#[derive(Debug)]
pub struct CollatorKeysData {
    pub account: AccountBytes,
    pub keys: Option<CollatorSessionKeys>,
}

/// Collator status data combining account and its collator status
#[derive(Debug)]
pub struct CollatorStatusData {
    pub account: AccountBytes,
    pub status: CollatorStatus,
}

/// Collator deposit data combining account and its collator deposit
#[derive(Debug)]
pub struct CollatorDepositData {
    pub account: AccountBytes,
    pub deposit: Deposit,
}

/// Response types from chain storage queries
/// This enum allows heterogeneous collection of different data types
#[derive(Debug)]
pub enum Response {
    Era(Data<Era>),
    Epoch(Data<Epoch>),
    TotalStaked(Data<Permill>),
    AuthorityStatus(Data<AuthorityStatus>),
    AuthorityEraPoints(Data<AuthorityPoints>),
    AuthorityPoints(Data<AuthorityPoints>),
    StakeOverview(Data<StakeOverviewData>),
    StakeLedger(Data<StakeLedgerData>),
    ValidatorPrefs(Data<ValidatorPrefsData>),
    ValidatorPrefsNext(Data<ValidatorPrefsData>),
    ValidatorPayee(Data<ValidatorPayeeData>),
    Nominations(Data<NominationsData>),
    NominatorStakeLedger(Data<StakeLedgerData>),
    NominatorPayee(Data<ValidatorPayeeData>),
    NominatorSupportedProxy(Data<SupportedProxyData>),
    ValidatorNextKeys(Data<ValidatorKeysData>),
    ValidatorQueuedKeys(Data<ValidatorKeysData>),
    Identity(Data<IdentityData>),
    ActiveValidators(Data<u32>),
    ActiveNominators(Data<u32>),
    TotalValidators(Data<u32>),
    TotalNominators(Data<u32>),
    NominationsQuota(Data<u32>),
    TxSubmitted(Data<TransactionProgress<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>>),
    TxValidated,
    TxBroadcasted,
    TxNoLongerInBestBlock,
    TxInBestBlock(H256),
    TxInFinalizedBlock(H256),
    TxSuccess,
    TxError(String),
    EventBonded(Data<AmountData>),
    EventUnbonded(Data<ChunkData>),
    EventWithdrawn(Data<AmountData>),
    SupportedProxy(Data<SupportedProxyData>),
    Balance(Data<BalanceData>),
    CollatorBalance(Data<BalanceData>),
    NominatorBalance(Data<BalanceData>),
    AuraAuthorities(Data<Vec<AccountBytes>>),
    SessionValidators(Data<Vec<AccountBytes>>),
    AllValidators(Data<Vec<(AccountBytes, ValidatorPrefs)>>),
    Invulnerables(Data<Vec<AccountBytes>>),
    Candidates(Data<Vec<(AccountBytes, Deposit)>>),
    LastAuthoredBlock(Data<LastAuthoredBlockData>),
    CollatorIdentity(Data<IdentityData>),
    NominatorIdentity(Data<IdentityData>),
    CollatorNextKeys(Data<CollatorKeysData>),
    CollatorQueuedKeys(Data<CollatorKeysData>),
    CollatorSupportedProxy(Data<SupportedProxyData>),
    CollatorStatus(Data<CollatorStatusData>),
    CollatorDeposit(Data<CollatorDepositData>),
    SlotDuration(Data<u64>),
    SessionIndex(Data<u32>),
}

// Some constructors for convenience

impl Response {
    pub fn era(era: Era) -> Self {
        Response::Era(Data::new(era))
    }

    pub fn epoch(epoch: Epoch) -> Self {
        Response::Epoch(Data::new(epoch))
    }

    pub fn total_staked(value: Permill) -> Self {
        Response::TotalStaked(Data::new(value))
    }

    pub fn authority_status(account: AccountBytes, status: ValidatorStatus) -> Self {
        Response::AuthorityStatus(Data::new(AuthorityStatus { account, status }))
    }

    pub fn authority_era_points(account: AccountBytes, points: Points) -> Self {
        Response::AuthorityEraPoints(Data::new(AuthorityPoints { account, points }))
    }

    pub fn authority_points(account: AccountBytes, points: Points) -> Self {
        Response::AuthorityPoints(Data::new(AuthorityPoints { account, points }))
    }

    pub fn stake_overview(account: AccountBytes, overview: Option<StakeOverview>) -> Self {
        Response::StakeOverview(Data::new(StakeOverviewData { account, overview }))
    }

    pub fn stake_ledger(account: AccountBytes, ledger: Option<StakeLedger>) -> Self {
        Response::StakeLedger(Data::new(StakeLedgerData { account, ledger }))
    }

    pub fn active_validators(value: u32) -> Self {
        Response::ActiveValidators(Data::new(value))
    }

    pub fn active_nominators(value: u32) -> Self {
        Response::ActiveNominators(Data::new(value))
    }

    pub fn total_validators(value: u32) -> Self {
        Response::TotalValidators(Data::new(value))
    }

    pub fn nominations_quota(value: u32) -> Self {
        Response::NominationsQuota(Data::new(value))
    }

    pub fn total_nominators(value: u32) -> Self {
        Response::TotalNominators(Data::new(value))
    }

    pub fn validator_prefs(account: AccountBytes, prefs: Option<ValidatorPrefs>) -> Self {
        Response::ValidatorPrefs(Data::new(ValidatorPrefsData { account, prefs }))
    }

    pub fn validator_prefs_next(account: AccountBytes, prefs: Option<ValidatorPrefs>) -> Self {
        Response::ValidatorPrefsNext(Data::new(ValidatorPrefsData { account, prefs }))
    }

    pub fn validator_payee(account: AccountBytes, payee: Payee) -> Self {
        Response::ValidatorPayee(Data::new(ValidatorPayeeData { account, payee }))
    }

    pub fn nominations(account: AccountBytes, nominations: Option<Nominations>) -> Self {
        Response::Nominations(Data::new(NominationsData {
            account,
            nominations,
        }))
    }

    pub fn validator_next_keys(account: AccountBytes, keys: Option<Keys>) -> Self {
        Response::ValidatorNextKeys(Data::new(ValidatorKeysData { account, keys }))
    }

    pub fn validator_queued_keys(account: AccountBytes, keys: Option<Keys>) -> Self {
        Response::ValidatorQueuedKeys(Data::new(ValidatorKeysData { account, keys }))
    }

    pub fn identity(account: AccountBytes, identity: Option<Identity>) -> Self {
        Response::Identity(Data::new(IdentityData { account, identity }))
    }

    pub fn transaction_submitted(
        progress: TransactionProgress<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    ) -> Self {
        Response::TxSubmitted(Data::new(progress))
    }

    pub fn event_bonded(account: AccountBytes, amount: Amount) -> Self {
        Response::EventBonded(Data::new(AmountData { account, amount }))
    }

    pub fn event_unbonded(account: AccountBytes, chunk: Chunk) -> Self {
        Response::EventUnbonded(Data::new(ChunkData { account, chunk }))
    }

    pub fn event_withdrawn(account: AccountBytes, amount: Amount) -> Self {
        Response::EventWithdrawn(Data::new(AmountData { account, amount }))
    }

    pub fn supported_proxy(account: AccountBytes, proxy_type: SupportedProxy) -> Self {
        Response::SupportedProxy(Data::new(SupportedProxyData {
            account,
            proxy_type,
            proxy_account: None,
        }))
    }

    pub fn collator_supported_proxy(account: AccountBytes, proxy_type: SupportedProxy) -> Self {
        Response::CollatorSupportedProxy(Data::new(SupportedProxyData {
            account,
            proxy_type,
            proxy_account: None,
        }))
    }

    /// Sets the proxy account the supported proxy was found for, when the response is one.
    pub fn with_proxy_account(self, proxy_account: AccountBytes) -> Self {
        match self {
            Response::SupportedProxy(mut data) => {
                data.value.proxy_account = Some(proxy_account);
                Response::SupportedProxy(data)
            }
            Response::CollatorSupportedProxy(mut data) => {
                data.value.proxy_account = Some(proxy_account);
                Response::CollatorSupportedProxy(data)
            }
            Response::NominatorSupportedProxy(mut data) => {
                data.value.proxy_account = Some(proxy_account);
                Response::NominatorSupportedProxy(data)
            }
            other => other,
        }
    }

    pub fn balance(account: AccountBytes, balance: Balance) -> Self {
        Response::Balance(Data::new(BalanceData { account, balance }))
    }

    pub fn collator_balance(account: AccountBytes, balance: Balance) -> Self {
        Response::CollatorBalance(Data::new(BalanceData { account, balance }))
    }

    pub fn aura_authorities(authorities: Vec<AccountBytes>) -> Self {
        Response::AuraAuthorities(Data::new(authorities))
    }

    pub fn all_validators(validators: Vec<(AccountBytes, ValidatorPrefs)>) -> Self {
        Response::AllValidators(Data::new(validators))
    }

    pub fn session_validators(validators: Vec<AccountBytes>) -> Self {
        Response::SessionValidators(Data::new(validators))
    }

    pub fn invulnerables(invulnerables: Vec<AccountBytes>) -> Self {
        Response::Invulnerables(Data::new(invulnerables))
    }

    pub fn candidates(candidates: Vec<(AccountBytes, Deposit)>) -> Self {
        Response::Candidates(Data::new(candidates))
    }

    pub fn last_authored_block(account: AccountBytes, block: u64) -> Self {
        Response::LastAuthoredBlock(Data::new(LastAuthoredBlockData { account, block }))
    }

    pub fn collator_identity(account: AccountBytes, identity: Option<Identity>) -> Self {
        Response::CollatorIdentity(Data::new(IdentityData { account, identity }))
    }

    pub fn nominator_identity(account: AccountBytes, identity: Option<Identity>) -> Self {
        Response::NominatorIdentity(Data::new(IdentityData { account, identity }))
    }

    pub fn collator_next_keys(account: AccountBytes, keys: Option<CollatorSessionKeys>) -> Self {
        Response::CollatorNextKeys(Data::new(CollatorKeysData { account, keys }))
    }

    pub fn collator_queued_keys(account: AccountBytes, keys: Option<CollatorSessionKeys>) -> Self {
        Response::CollatorQueuedKeys(Data::new(CollatorKeysData { account, keys }))
    }

    pub fn collator_status(account: AccountBytes, status: CollatorStatus) -> Self {
        Response::CollatorStatus(Data::new(CollatorStatusData { account, status }))
    }

    pub fn collator_deposit(account: AccountBytes, deposit: Deposit) -> Self {
        Response::CollatorDeposit(Data::new(CollatorDepositData { account, deposit }))
    }

    pub fn slot_duration(duration_ms: u64) -> Self {
        Response::SlotDuration(Data::new(duration_ms))
    }

    pub fn session_index(index: u32) -> Self {
        Response::SessionIndex(Data::new(index))
    }
}
