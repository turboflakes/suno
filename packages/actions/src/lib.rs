use bytes::Bytes;
use image::DynamicImage;
use sp_arithmetic::Permill;
use subxt::utils::{AccountId32, H256};
use suno_config::SupportedRuntime;
use suno_primitives::{
    aura::Deposit,
    babe::Epoch,
    balance::Balance,
    call::Call,
    collator::CollatorStatus,
    identity::Identity,
    network::ConnectionState,
    proxy::ProxyKey,
    session::{CollatorSessionKeys, Keys},
    staking::{Chunk, Era, Nominations, Payee, StakeLedger, StakeOverview, ValidatorPrefs},
    validator::ValidatorStatus,
    AccountKey,
};
use suno_update::{AssetName, Checksum, Release};

type ValidatorKey = AccountKey;
type CollatorKey = AccountKey;
type NominatorKey = AccountKey;
type ChainKey = SupportedRuntime;
type AccountBytes = [u8; 32];
type BlockNumber = u64;
type BlockHash = H256;
type Amount = u128;
type Points = u32;
type Counter = u32;
type Version = String;

/// Application actions.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Navigation actions
    Navigation(NavigationAction),
    /// Popup actions
    Popup(PopupAction),
    /// Input related actions
    Input(InputAction),
    /// Filter of the list displayed
    Filter(FilterAction),
    /// Network related actions
    Chain(ChainAction),
    /// Validator actions
    Validator(ValidatorAction),
    /// Transaction related actions
    Transaction(TxAction),
    /// Collator actions
    Collator(CollatorAction),
    /// Nominator actions
    Nominator(NominatorAction),
    ///
    /// QrScanner actions
    Scanner(ScannerAction),
    /// System actions
    System(SystemAction),
    /// Update related actions
    Update(UpdateAction),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavigationAction {
    MoveUp,
    MoveDown,
    ExtendUp,
    ExtendDown,
    SectionUp,
    SectionDown,
    PrevTab,
    NextTab,
    NextWindow,
    PrevWindow,
    Reset,
    Copy,
    ToggleMask,
    ToggleView,
    TogglePin,
    StartChord,
    EndChord,
}

type SpecVersion = u32;
type ProxyIdentity = String;
type StashIdentity = String;
type CallDataBytes = Vec<u8>;
type QrBytes = Vec<u8>;
type QrSignature = Vec<u8>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmationContext {
    pub runtime: SupportedRuntime,
    pub spec_version: SpecVersion,
    pub proxy_identity: ProxyIdentity,
    pub proxy_account: AccountId32,
    pub stash_identity: StashIdentity,
    pub call: Call,
    pub call_data_bytes: CallDataBytes,
    pub qr_bytes: QrBytes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainSpecsContext {
    pub runtime: SupportedRuntime,
    pub spec_version: SpecVersion,
    pub qr_bytes: QrBytes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataContext {
    pub runtime: SupportedRuntime,
    pub spec_version: SpecVersion,
    pub qr_bytes: QrBytes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopupAction {
    Open,
    OpenThemeMenu,
    OpenFeatures,
    OpenCall(Box<Call>),
    Confirm,
    ToggleFeature,
    ResetFeature,
    ShowConfirmAndSign(Box<ConfirmationContext>),
    ShowChainSpecsQrcode(Box<ChainSpecsContext>),
    ShowMetadataQrcode(Box<MetadataContext>),
    Close,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    Char(char),
    AutoComplete,
    Enter,
    Delete,
    CursorLeft,
    CursorRight,
    Editing(Option<char>),
    Unfocus,
    Lock,
    Paste(String),
    PasteClipboard,
    Success(String),
    Error(String),
}

/// Actions of the filter shown on top of the validators and the collators lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterAction {
    /// Start typing the filter of the list displayed
    Open,
    /// Start typing the filter of the list displayed, with the character typed in the list
    Start(char),
    Char(char),
    Delete,
    CursorLeft,
    CursorRight,
    Paste(String),
    /// Keep the filter and go to the list, to select its first row
    Select,
    /// Remove the filter
    Clear,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainAction {
    UpdateConnectionState(ChainKey, ConnectionState),
    UpdateBestBlock(ChainKey, BlockNumber),
    UpdateFinalizedBlock(ChainKey, BlockNumber, BlockHash),
    UpdateEra(ChainKey, Era),
    UpdateEpoch(ChainKey, Epoch),
    UpdateTotalStaked(ChainKey, Permill),
    UpdateActiveValidators(ChainKey, Counter),
    UpdateTotalValidators(ChainKey, Counter),
    UpdateActiveNominators(ChainKey, Counter),
    UpdateTotalNominators(ChainKey, Counter),
    UpdateNominationsQuota(ChainKey, Counter),
    UpdateCurrentSlot(ChainKey, BlockNumber, u64),
    UpdateSlotDuration(ChainKey, u64),
    UpdateSessionIndex(ChainKey, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NominatorAction {
    UpdateNominations(NominatorKey, Option<Nominations>),
    UpdateStakeLedger(NominatorKey, StakeLedger),
    UpdatePayee(NominatorKey, Payee),
    AddProxy(NominatorKey, ProxyKey),
    UpdateBalance(NominatorKey, Balance),
    AddAmountToStakeLedger(NominatorKey, Amount),
    SubChunkFromStakeLedger(NominatorKey, Chunk),
    AddAmountToBalance(NominatorKey, Amount),
    UpdateIdentity(NominatorKey, Identity),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollatorAction {
    UpdateAuraAuthorities(SupportedRuntime, Vec<AccountBytes>),
    UpdateInvulnerables(SupportedRuntime, Vec<AccountBytes>),
    UpdateCandidates(SupportedRuntime, Vec<(AccountBytes, Deposit)>),
    UpdateAuthoredBlock(SupportedRuntime, BlockNumber, u64),
    UpdateLastAuthoredBlock(CollatorKey, BlockNumber),
    UpdateIdentity(AccountBytes, Identity),
    UpdateNextKeys(CollatorKey, Option<CollatorSessionKeys>),
    UpdateQueuedKeys(CollatorKey, Option<CollatorSessionKeys>),
    UpdateStatus(CollatorKey, CollatorStatus),
    UpdateDeposit(CollatorKey, Deposit),
    UpdateBalance(CollatorKey, Balance),
    AddProxy(CollatorKey, ProxyKey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidatorAction {
    UpdateAllValidators(SupportedRuntime, Vec<(AccountBytes, ValidatorPrefs)>),
    UpdateValidatorPrefs(ValidatorKey, ValidatorPrefs),
    UpdateValidatorPrefsNext(ValidatorKey, ValidatorPrefs),
    UpdatePoints(ValidatorKey, Points),
    UpdateEraPoints(ValidatorKey, Points),
    UpdateIdentity(ValidatorKey, Identity),
    UpdateStakeOverview(ValidatorKey, StakeOverview),
    UpdateStakeLedger(ValidatorKey, StakeLedger),
    UpdatePayee(ValidatorKey, Payee),
    UpdateNextKeys(ValidatorKey, Option<Keys>),
    UpdateQueuedKeys(ValidatorKey, Option<Keys>),
    AddAmountToStakeLedger(ValidatorKey, Amount),
    SubChunkFromStakeLedger(ValidatorKey, Chunk),
    UpdateStatus(ValidatorKey, ValidatorStatus),
    AddProxy(ValidatorKey, ProxyKey),
    UpdateBalance(ValidatorKey, Balance),
    AddAmountToBalance(ValidatorKey, Amount),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxAction {
    Processing,
    Message(&'static str),
    InBestBlock(BlockHash),
    InFinalizedBlock(BlockHash),
    Success,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemAction {
    Quit,
    Update,
    Tick,
    Noop,
    Error(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScannerAction {
    Init,
    Decoded(QrSignature),
    Frame(DynamicImage),
    Error(String),
}

/// Thread action messages, useful to be used in private channels and controlling threads from the app,
/// eg. stopping a scanner thread.
pub enum ThreadAction {
    Stop,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UpdateAction {
    NewVersionAvailable(Version),
    Start,
    Download(Release),
    Validate(AssetName, Bytes, Checksum),
    Complete,
    Error,
}
