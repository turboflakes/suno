use crate::{
    call::Call,
    display::{format_millis, format_planks, get_elapsed_millis},
    identity::Identity,
    key::AccountKey,
    node_account::{AccountDisplay, NodeAccount, NodeHost},
    origin::Origin,
    proxy::{select_proxy, ProxyKey, SupportedProxy},
    session::CollatorSessionKeys,
};
use std::collections::HashSet;
use subxt::utils::AccountId32;
use suno_config::{CustomCommand, Host, SshConfig, SupportedRuntime};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CollatorStatus {
    /// Collator is an permissionless authority in the current Aura slot set, displayed as [P]
    Permissionless,
    /// Collator is part of the fixed invulnerable set, displayed as [I]
    Invulnerable,
    /// Collator is a registered candidate to become an authority, displayed as [C]
    Candidate,
    /// Collator that has signalled its intent to leave and remains active until
    /// the end of the current session, displayed as [E]
    Exiting,
    /// Collator status is unknown or not yet determined, displayed as [U]
    #[default]
    Unknown,
}

impl std::fmt::Display for CollatorStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Permissionless => write!(f, "[P]"),
            Self::Invulnerable => write!(f, "[I]"),
            Self::Candidate => write!(f, "[C]"),
            Self::Exiting => write!(f, "[E]"),
            Self::Unknown => write!(f, "[U]"),
        }
    }
}

type Amount = u128;

/// Specific types using composition
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collator {
    pub account: NodeAccount,
    /// Where the collator was listed from.
    pub origin: Origin,
    pub deposit: Amount,
    pub last_block_authored: Option<u64>,
    pub last_block_authored_ts: Option<u128>,
    // Aura slot the last few produced blocks were claimed for, and how many
    // consecutive blocks have been observed authored under that same slot.
    pub last_slot: Option<u64>,
    pub blocks_in_slot: u32,
    // Session public keys currently active, from `Session::NextKeys`
    pub next_keys: Option<CollatorSessionKeys>,
    // Session public keys queued for the next session, from `Session::QueuedKeys`
    pub queued_keys: Option<CollatorSessionKeys>,
    // Proxy accounts linked to the collator
    pub proxies: HashSet<ProxyKey>,
    pub host_rpc: Host,
    pub ssh: Option<SshConfig>,
    pub commands: Vec<CustomCommand>,
    pub status: CollatorStatus,
}

impl Collator {
    pub fn new(runtime: SupportedRuntime, stash: AccountId32) -> Self {
        Self {
            account: NodeAccount::new(runtime, stash),
            origin: Origin::Config,
            deposit: 0,
            last_block_authored: None,
            last_block_authored_ts: None,
            last_slot: None,
            blocks_in_slot: 0,
            next_keys: None,
            queued_keys: None,
            proxies: HashSet::new(),
            host_rpc: Host::default(),
            ssh: None,
            commands: Vec::new(),
            status: CollatorStatus::default(),
        }
    }

    /// Instantiates a new collator that isn't listed in the config.
    pub fn new_on_chain(runtime: SupportedRuntime, stash: AccountId32) -> Self {
        Self {
            origin: Origin::OnChain,
            ..Self::new(runtime, stash)
        }
    }

    // Getter methods if needed
    pub fn key(&self) -> &AccountKey {
        self.account.account_key()
    }

    pub fn runtime(&self) -> SupportedRuntime {
        self.account.runtime()
    }

    pub fn identity(&self) -> Option<&Identity> {
        self.account.identity().as_ref()
    }

    pub fn free_balance(&self) -> u128 {
        self.account.free_balance()
    }

    pub fn free_balance_extended(&self, decimal_places: usize) -> (u128, String) {
        (
            self.account.free_balance(),
            self.account.free_balance_as_str(decimal_places),
        )
    }

    pub fn total_balance(&self) -> u128 {
        self.account.total_balance()
    }

    pub fn total_balance_extended(&self, decimal_places: usize) -> (u128, String) {
        (
            self.account.total_balance(),
            self.account.total_balance_as_str(decimal_places),
        )
    }

    pub fn display_name(&self, size: usize) -> String {
        if let Some(identity) = self.identity() {
            format!(
                "{} ({})",
                identity.truncate(6 * size),
                self.to_compact_string(size)
            )
        } else {
            self.to_compact_string(size)
        }
    }

    pub fn display_identity(&self) -> String {
        if let Some(identity) = self.identity() {
            identity.to_string()
        } else {
            self.to_compact_string(6)
        }
    }

    pub fn set_identity(&mut self, identity: Option<Identity>) {
        self.account.set_identity(identity);
    }

    pub fn status(&self) -> &CollatorStatus {
        &self.status
    }

    pub fn set_status(&mut self, status: CollatorStatus) {
        self.status = status;
    }

    pub fn deposit(&self) -> Amount {
        self.deposit
    }

    pub fn deposit_extended(&self, decimal_places: usize) -> (u128, String) {
        (self.deposit, self.deposit_as_str(decimal_places))
    }

    fn deposit_as_str(&self, decimal_places: usize) -> String {
        let value = format_planks(self.deposit, self.account.token_decimals(), decimal_places);
        format!("{}{}", value, self.account.token_symbol())
    }

    pub fn set_deposit(&mut self, value: Amount) {
        self.deposit = value;
    }

    pub fn is_permissionless(&self) -> bool {
        self.status == CollatorStatus::Permissionless
    }

    pub fn is_invulnerable(&self) -> bool {
        self.status == CollatorStatus::Invulnerable
    }

    pub fn is_candidate(&self) -> bool {
        self.status == CollatorStatus::Candidate
    }

    pub fn is_exiting(&self) -> bool {
        self.status == CollatorStatus::Exiting
    }

    pub fn is_unknown(&self) -> bool {
        self.status == CollatorStatus::Unknown
    }

    pub fn is_authority_or_candidate(&self) -> bool {
        self.status != CollatorStatus::Unknown
    }

    pub fn is_permissionless_or_candidate(&self) -> bool {
        self.is_permissionless() || self.is_candidate()
    }

    pub fn is_exiting_or_unknown(&self) -> bool {
        self.is_exiting() || self.is_unknown()
    }

    pub fn is_authority(&self) -> bool {
        self.is_permissionless() || self.is_invulnerable()
    }

    pub fn has_keys(&self) -> bool {
        self.next_keys.is_some()
    }

    pub fn last_block_authored(&self) -> Option<u64> {
        self.last_block_authored
    }

    pub fn set_last_block_authored(&mut self, block_number: u64, ts: u128) {
        self.last_block_authored = Some(block_number);
        self.last_block_authored_ts = Some(ts);
    }

    /// Returns how long ago the last produced block was authored, if known.
    pub fn last_block_authored_ago(&self) -> Option<String> {
        let ts = self.last_block_authored_ts?;
        Some(format_millis(get_elapsed_millis(ts), true, false))
    }

    /// Number of blocks this collator has authored under `current_slot` so far.
    /// With async backing, a single slot claim can cover more than one block, up
    /// to the runtime's `block_processing_velocity`. Returns 0 once `current_slot`
    /// moves past the slot the stored count was last recorded for, so the count
    /// doesn't linger from a previous turn before this collator authors again.
    pub fn blocks_in_slot(&self, current_slot: u64) -> u32 {
        if self.last_slot == Some(current_slot) {
            self.blocks_in_slot
        } else {
            0
        }
    }

    /// Increments the block count for the given Aura slot, either starting a new
    /// count for a new slot or bumping the existing count for the current slot.
    pub fn increment_block_in_slot(&mut self, slot: u64) {
        if self.last_slot == Some(slot) {
            self.blocks_in_slot += 1;
        } else {
            self.last_slot = Some(slot);
            self.blocks_in_slot = 1;
        }
    }

    pub fn queued_keys(&self) -> Option<CollatorSessionKeys> {
        self.queued_keys
    }

    pub fn set_queued_keys(&mut self, keys: Option<CollatorSessionKeys>) {
        self.queued_keys = keys;
    }

    pub fn next_keys(&self) -> Option<CollatorSessionKeys> {
        self.next_keys
    }

    pub fn set_next_keys(&mut self, keys: Option<CollatorSessionKeys>) {
        self.next_keys = keys;
    }

    /// True if a next-session key has been set and differs from the currently queued one,
    /// i.e. the collator has rotated keys and the change hasn't taken effect yet.
    pub fn is_next_keys_changed(&self) -> bool {
        self.next_keys.is_some() && self.next_keys != self.queued_keys
    }

    pub fn display_queued_keys(&self, size: usize) -> String {
        match self.queued_keys {
            Some(keys) => format!("[{}..]", &hex::encode(keys.aura)[..size]),
            None => "".to_string(),
        }
    }

    pub fn display_next_keys(&self, size: usize) -> String {
        match self.next_keys {
            Some(keys) => format!("[{}..]", &hex::encode(keys.aura)[..size]),
            None => "".to_string(),
        }
    }

    /// Returns this collator's position in the given Aura authority rotation, if present.
    pub fn slot_index(&self, authorities: &[[u8; 32]]) -> Option<usize> {
        let stash_bytes: [u8; 32] = *self.stash().as_ref();
        authorities.iter().position(|a| *a == stash_bytes)
    }

    /// Returns true if this collator is the Aura author for `current_slot`, per the
    /// round-robin rule `authorities[slot % authorities.len()]`.
    pub fn is_current_slot_author(&self, authorities: &[[u8; 32]], current_slot: u64) -> bool {
        let n = authorities.len() as u64;
        if n == 0 {
            return false;
        }
        self.slot_index(authorities) == Some((current_slot % n) as usize)
    }

    /// Returns the next slot at which this collator is expected to author a block,
    /// based on the Aura round-robin rule `authorities[slot % authorities.len()]`.
    pub fn next_slot(&self, authorities: &[[u8; 32]], current_slot: u64) -> Option<u64> {
        let n = authorities.len() as i64;
        if n == 0 {
            return None;
        }
        let idx = self.slot_index(authorities)? as i64;
        let current_mod = (current_slot % n as u64) as i64;
        let delta = (idx - current_mod).rem_euclid(n);
        let delta = if delta == 0 { n } else { delta };

        Some(current_slot + delta as u64)
    }

    /// Returns a human-readable countdown until `next_slot`, given the constant slot
    /// duration and how long ago `current_slot` was last observed.
    pub fn next_slot_countdown(
        &self,
        authorities: &[[u8; 32]],
        current_slot: u64,
        slot_duration_ms: u64,
        current_slot_ts: u128,
    ) -> Option<String> {
        let next_slot = self.next_slot(authorities, current_slot)?;
        let total_ms = (next_slot - current_slot) * slot_duration_ms;
        let remaining_ms = total_ms.saturating_sub(get_elapsed_millis(current_slot_ts));

        Some(format_millis(remaining_ms, true, false))
    }

    pub fn is_proxy_valid(&self) -> bool {
        self.proxies.iter().any(|p| {
            p.is_non_transfer_valid() || p.is_collator_valid() || p.is_session_keys_valid()
        })
    }

    pub fn has_proxies(&self) -> bool {
        !self.proxies.is_empty()
    }

    pub fn proxies_as_str(&self) -> String {
        let mut proxies = self
            .proxies
            .iter()
            .filter(|p| p.is_valid())
            .cloned()
            .collect::<Vec<_>>();

        if proxies.is_empty() {
            return String::new();
        }

        proxies.sort();
        format!(
            "[{}]",
            proxies
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(",")
        )
    }

    /// The signer to make the `call`, and its proxy type, see `select_proxy`.
    pub fn get_proxy_for(
        &self,
        runtime: SupportedRuntime,
        call: &Call,
    ) -> Option<(AccountId32, SupportedProxy)> {
        select_proxy(&self.proxies, runtime, call)
    }

    pub fn is_tracked(&self) -> bool {
        self.origin.is_tracked()
    }

    pub fn has_commands_available(&self) -> bool {
        !self.commands.is_empty()
    }
}

impl AccountDisplay for Collator {
    fn stash(&self) -> AccountId32 {
        self.account.stash()
    }

    fn account_format(&self) -> u16 {
        self.account.account_format()
    }
}

impl NodeHost for Collator {
    type SessionKeys = CollatorSessionKeys;

    fn node_account(&self) -> &NodeAccount {
        &self.account
    }

    fn ssh(&self) -> Option<&SshConfig> {
        self.ssh.as_ref()
    }

    fn host_rpc(&self) -> &Host {
        &self.host_rpc
    }

    fn next_session_keys(&self) -> Option<CollatorSessionKeys> {
        self.next_keys
    }

    fn queued_session_keys(&self) -> Option<CollatorSessionKeys> {
        self.queued_keys
    }
}
