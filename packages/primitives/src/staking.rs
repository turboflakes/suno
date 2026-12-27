use crate::display::{format_millis, to_compact_string};
use crate::key::AccountBytes;
use serde::{Deserialize, Serialize};
use sp_arithmetic::Perbill;
use std::{
    str::FromStr,
    time::{SystemTime, UNIX_EPOCH},
};
use subxt::utils::AccountId32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Era {
    // Era index
    index: u32,
    // Timestamp when the era started
    start_ts: u64,
    // Session that the era started
    start_session: u64,
    // Sessions per era
    sessions_per_era: u32,
}

impl Era {
    pub fn new(index: u32, start_ts: u64, start_session: u64, sessions_per_era: u32) -> Self {
        Self {
            index,
            start_ts,
            start_session,
            sessions_per_era,
        }
    }

    pub fn index(&self) -> u32 {
        self.index
    }

    pub fn duration(&self, blocks_per_session: u64) -> u64 {
        self.sessions_per_era as u64 * blocks_per_session
    }

    fn duration_ms(&self, blocks_per_session: u64, block_time_ms: u64) -> u64 {
        self.duration(blocks_per_session) * block_time_ms
    }

    pub fn progress(&self, blocks_per_session: u64, block_time_ms: u64) -> f64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();

        let diff = now - self.start_ts as u128;
        diff as f64 / self.duration_ms(blocks_per_session, block_time_ms) as f64
    }

    pub fn countdown_time(&self, blocks_per_session: u64, block_time_ms: u64) -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();

        let duration = self.duration_ms(blocks_per_session, block_time_ms);

        if duration < (now - self.start_ts as u128) as u64 {
            return format_millis(0, true, false);
        }

        let diff = duration - (now - self.start_ts as u128) as u64;

        format_millis(diff, true, false)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
pub struct ValidatorPrefs {
    pub commission: Perbill,
    pub blocked: bool,
}

impl ValidatorPrefs {
    pub fn new(commission: Perbill, blocked: bool) -> Self {
        Self {
            commission,
            blocked,
        }
    }

    pub fn commission(&self) -> u32 {
        self.commission.deconstruct()
    }

    pub fn commission_as_percentage(&self, decimal_places: usize) -> String {
        let percentage = self.commission() as f64 / 10_000_000.0;
        let formatted = format!("{:.prec$}", percentage, prec = decimal_places);
        let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
        format!("{}%", trimmed)
    }

    pub fn blocked(&self) -> bool {
        self.blocked
    }

    pub fn blocked_symbol(&self) -> &'static str {
        if self.blocked {
            "⊘"
        } else {
            ""
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
pub struct StakeOverview {
    pub own: u128,
    pub total: u128,
    pub nominators_count: u32,
}

impl StakeOverview {
    pub fn new(own: u128, total: u128, nominators_count: u32) -> Self {
        Self {
            own,
            total,
            nominators_count,
        }
    }

    pub fn own(&self) -> u128 {
        self.own
    }

    pub fn total(&self) -> u128 {
        self.total
    }

    pub fn nominators_count(&self) -> u32 {
        self.nominators_count
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct Chunk {
    pub era: u32,
    pub value: u128,
}

impl Chunk {
    pub fn new(era: u32, value: u128) -> Self {
        Self { era, value }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct StakeLedger {
    pub active: u128,
    pub total: u128,
    pub unlocking: Vec<Chunk>,
}

impl StakeLedger {
    pub fn new(active: u128, total: u128, unlocking: Vec<Chunk>) -> Self {
        Self {
            active,
            total,
            unlocking,
        }
    }

    pub fn active(&self) -> u128 {
        self.active
    }

    pub fn total(&self) -> u128 {
        self.total
    }

    pub fn unlocking(&self) -> &[Chunk] {
        &self.unlocking
    }

    /// The ledger with `amount` more bonded.
    pub fn with_amount_added(&self, amount: u128) -> Self {
        Self {
            active: self.active.saturating_add(amount),
            total: self.total.saturating_add(amount),
            unlocking: self.unlocking.clone(),
        }
    }

    /// The ledger with the `chunk` moved from the bonded stake to unlocking.
    pub fn with_chunk_unbonded(&self, chunk: Chunk) -> Self {
        let unlocking = if self.unlocking.is_empty() {
            vec![chunk.clone()]
        } else {
            self.unlocking
                .iter()
                .map(|c| {
                    if c.era == chunk.era {
                        Chunk {
                            era: c.era,
                            value: c.value.saturating_add(chunk.value),
                        }
                    } else {
                        c.clone()
                    }
                })
                .collect()
        };
        Self {
            active: self.active.saturating_sub(chunk.value),
            total: self.total.saturating_sub(chunk.value),
            unlocking,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Payee {
    #[default]
    None,
    Staked,
    Stash,
    Account(AccountId32),
}

impl Payee {
    pub fn to_compact_string(&self, format: u16, size: usize) -> String {
        match self {
            Self::None | Self::Staked | Self::Stash { .. } => self.to_string(),
            Self::Account(account) => to_compact_string(account, format, size),
        }
    }
}

impl std::fmt::Display for Payee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => write!(f, "none"),
            Self::Staked => write!(f, "staked"),
            Self::Stash { .. } => write!(f, "stash"),
            Self::Account(account) => write!(f, "account {}", account),
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum PayeeError {
    #[error("Argument must be one of: {0}")]
    UnknownArgument(String),
    #[error("Invalid address: {0}")]
    InvalidAddress(String),
}

impl FromStr for Payee {
    type Err = PayeeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Ok(Payee::None);
        }
        match s.split_once(' ') {
            None => match s {
                "staked" => Ok(Payee::Staked),
                "stash" => Ok(Payee::Stash),
                "none" => Ok(Payee::None),
                _ => Err(PayeeError::UnknownArgument(
                    "staked|stash|none|account <address>".to_string(),
                )),
            },
            Some((argument, account)) => match argument {
                "account" => {
                    let acc = AccountId32::from_str(account)
                        .map_err(|_| PayeeError::InvalidAddress(account.to_string()))?;
                    Ok(Payee::Account(acc))
                }
                _ => Err(PayeeError::UnknownArgument(
                    "staked|stash|none|account <address>".to_string(),
                )),
            },
        }
    }
}

/// The targets a nominator has chosen
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Nominations {
    /// The validators nominated
    pub targets: Vec<AccountBytes>,
    /// The era in which the nominations were submitted
    pub submitted_in: u32,
    /// Whether the nominations were suppressed, e.g. after a slash
    pub suppressed: bool,
}

#[cfg(test)]
mod ledger_tests {
    use super::*;

    #[test]
    fn bonding_more_adds_to_the_active_and_the_total_stake() {
        let ledger = StakeLedger::new(100, 150, vec![Chunk::new(10, 50)]);
        let bonded = ledger.with_amount_added(40);
        assert_eq!(bonded, StakeLedger::new(140, 190, vec![Chunk::new(10, 50)]));
    }

    #[test]
    fn unbonding_moves_the_chunk_out_of_the_active_stake() {
        let ledger = StakeLedger::new(100, 100, vec![]);
        let unbonded = ledger.with_chunk_unbonded(Chunk::new(12, 30));
        assert_eq!(unbonded.active(), 70);
        assert_eq!(unbonded.unlocking(), &[Chunk::new(12, 30)]);
    }
}
