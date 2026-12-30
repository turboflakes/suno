use crate::entry::{AsBytes, ToDescription, ToHex, ToJson, ToMethod, ToPlaceholder};
use crate::session::{CollatorSessionKeys, Keys, KeysError, Proof, ProofError};
use crate::staking::{Payee, PayeeError};
use serde::{Deserialize, Serialize};
use sp_arithmetic::Perbill;
use std::str::FromStr;
use subxt::utils::{to_hex, AccountId32};
use suno_config::CustomCommand;

type Amount = u128;
type Description = String;
type Max = Option<(Amount, Description)>;
type CurrentDeposit = Option<(Amount, Description)>;

/// Which menu/role `Call::parse` is being invoked for. `set_keys`/`purge_keys` are
/// typed identically by the user either way; this is what lets `parse` resolve
/// them to the right variant (`SetKeys`/`PurgeKeys` for a validator, `SetSessionKeys`/
/// `PurgeSessionKeys` for a collator) without the caller having to type different text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CallContext {
    #[default]
    Validator,
    Collator,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Call {
    Bond {
        amount: u128,
        payee: Payee,
        max: Max,
    },
    BondExtra {
        amount: u128,
        max: Max,
    },
    Unbond {
        amount: u128,
        max: Max,
    },
    Rebond {
        amount: u128,
        max: Max,
    },
    WithdrawUnbonded {
        max: Max,
    },
    SetPayee {
        payee: Payee,
    },
    Validate {
        commission: Perbill,
        blocked: bool,
    },
    Chill,
    /// Nominates the targets drafted for a nominator, which replace the ones on-chain
    Nominate {
        targets: Vec<AccountId32>,
    },
    SetKeys {
        keys: Keys,
        proof: Proof,
    },
    PurgeKeys,
    SetSessionKeys {
        keys: CollatorSessionKeys,
        proof: Proof,
    },
    PurgeSessionKeys,
    RegisterAsCandidate,
    LeaveIntent,
    UpdateBond {
        new_deposit: u128,
        current_deposit: CurrentDeposit,
        max: Max,
    },
    TakeCandidateSlot {
        deposit: u128,
        target: AccountId32,
    },
    Custom(CustomCommand),
    // Specific chain commands
    // TODO: These should live in their own enum
    ChainSpecs {
        chain_name: String,
    },
    Metadata {
        chain_name: String,
    },
    /// Adds a validator stash to the list, scanning its address from the Vault when not given
    AddValidator {
        stash: Option<AccountId32>,
    },
    /// Removes a validator stash pinned from the TUI, scanning its address from the Vault when
    /// not given
    RemoveValidator {
        stash: Option<AccountId32>,
    },
    /// Adds a collator to the list, scanning its address from the Vault when not given
    AddCollator {
        stash: Option<AccountId32>,
    },
    /// Removes a collator pinned from the TUI, scanning its address from the Vault when not given
    RemoveCollator {
        stash: Option<AccountId32>,
    },
    /// Adds a nominator stash to the list, scanning its address from the Vault when not given
    AddNominator {
        stash: Option<AccountId32>,
    },
    /// Removes a nominator stash pinned from the TUI, scanning its address from the Vault when
    /// not given
    RemoveNominator {
        stash: Option<AccountId32>,
    },
    /// Sets the proxy account, scanning its address from the Vault when not given
    AddProxyAccount {
        account: Option<AccountId32>,
    },
    /// Removes a proxy account, added from the TUI, from the signers of the chain, scanning its
    /// address from the Vault when not given
    RemoveProxyAccount {
        account: Option<AccountId32>,
    },
    /// Discards the targets drafted for a nominator and not submitted
    ResetTargets,
}

#[derive(thiserror::Error, Debug)]
pub enum CallError {
    #[error("Command must be: {0}")]
    UnknownCommand(String),
    #[error("Optional must be: {0}")]
    UnknownOptional(String),
    #[error("Argument must be one of: {0}")]
    UnknownArgument(String),
    #[error("Invalid amount: {0}")]
    InvalidAmount(String),
    #[error("Invalid percentage: {0}")]
    InvalidPercentage(String),
    #[error("Invalid percentage {0}%, value must be between 0 and 100")]
    InvalidPercentageRange(String),
    #[error("Invalid address: {0}")]
    InvalidAddress(String),
    #[error("Invalid argument: {0}")]
    InvalidArgument(String),
    #[error("No argument provided")]
    MissingArgumentSilent,
    #[error("No extrinsic provided")]
    MissingExtrinsic,
    #[error("Invalid payee: {0}")]
    InvalidPayee(#[from] PayeeError),
    #[error("Invalid keys: {0}")]
    InvalidKeys(#[from] KeysError),
    #[error("Invalid proof: {0}")]
    InvalidProof(#[from] ProofError),
}

impl Call {
    pub fn parse(
        input: &str,
        decimals: u32,
        custom_commands: &[CustomCommand],
        context: CallContext,
    ) -> Result<Self, CallError> {
        match input.split_once(' ') {
            None => match input {
                "chill" => Ok(Self::Chill),
                "nominate" => Ok(Self::Nominate { targets: vec![] }),
                "purge_keys" => match context {
                    CallContext::Validator => Ok(Self::PurgeKeys),
                    CallContext::Collator => Ok(Self::PurgeSessionKeys),
                },
                "register_as_candidate" => Ok(Self::RegisterAsCandidate),
                "leave_intent" => Ok(Self::LeaveIntent),
                "withdraw_unbonded" => Ok(Self::WithdrawUnbonded { max: None }),
                "chain_specs" => Ok(Self::ChainSpecs {
                    chain_name: "".to_string(),
                }),
                "metadata" => Ok(Self::Metadata {
                    chain_name: "".to_string(),
                }),
                "add_validator" => Ok(Self::AddValidator { stash: None }),
                "remove_validator" => Ok(Self::RemoveValidator { stash: None }),
                "add_nominator" => Ok(Self::AddNominator { stash: None }),
                "remove_nominator" => Ok(Self::RemoveNominator { stash: None }),
                "add_collator" => Ok(Self::AddCollator { stash: None }),
                "remove_collator" => Ok(Self::RemoveCollator { stash: None }),
                "add_proxy_account" => Ok(Self::AddProxyAccount { account: None }),
                "remove_proxy_account" => Ok(Self::RemoveProxyAccount { account: None }),
                "reset_targets" => Ok(Self::ResetTargets),
                _ => {
                    // Match against custom commands by cmd designation or name
                    custom_commands
                        .iter()
                        .find(|c| c.cmd() == input || c.name.to_lowercase() == input)
                        .map(|c| Self::Custom(c.clone()))
                        .ok_or(CallError::MissingExtrinsic)
                }
            },
            Some((command, args)) => match command {
                "bond" => match args.split_once(' ') {
                    None => {
                        let amount = parse_standard_unit(args, decimals)?;
                        Ok(Self::Bond {
                            amount,
                            payee: Payee::None,
                            max: None,
                        })
                    }
                    Some((value, args)) => {
                        let amount = parse_standard_unit(value, decimals)?;
                        match args.split_once(' ') {
                            None => Err(CallError::UnknownOptional(
                                "payee <staked|stash|none|account <address>>".to_string(),
                            )),
                            Some(("payee", args)) => {
                                let payee = Payee::from_str(args)?;
                                Ok(Self::Bond {
                                    amount,
                                    payee,
                                    max: None,
                                })
                            }
                            Some((_other, _)) => Err(CallError::UnknownOptional(
                                "payee <staked|stash|none|account <address>>".to_string(),
                            )),
                        }
                    }
                },
                "bond_extra" => match args.split_once(' ') {
                    None => {
                        let amount = parse_standard_unit(args, decimals)?;
                        Ok(Self::BondExtra { amount, max: None })
                    }
                    _ => Err(CallError::InvalidArgument(input.to_string())),
                },
                "unbond" => match args.split_once(' ') {
                    None => {
                        let amount = parse_standard_unit(args, decimals)?;
                        Ok(Self::Unbond { amount, max: None })
                    }
                    _ => Err(CallError::InvalidArgument(input.to_string())),
                },
                "rebond" => match args.split_once(' ') {
                    None => {
                        let amount = parse_standard_unit(args, decimals)?;
                        Ok(Self::Rebond { amount, max: None })
                    }
                    _ => Err(CallError::InvalidArgument(input.to_string())),
                },
                "set_payee" => {
                    let payee = Payee::from_str(args)?;
                    Ok(Self::SetPayee { payee })
                }
                "set_keys" => match args.split_once(' ') {
                    None => Err(CallError::MissingArgumentSilent),
                    Some((keys, proof)) => {
                        let proof = Proof::from_str(proof).map_err(|e| match e {
                            ProofError::MissingHex => CallError::MissingArgumentSilent,
                            e => CallError::InvalidProof(e),
                        })?;
                        match context {
                            CallContext::Validator => {
                                let keys = Keys::from_str(keys).map_err(|e| match e {
                                    KeysError::MissingHex => CallError::MissingArgumentSilent,
                                    e => CallError::InvalidKeys(e),
                                })?;
                                Ok(Self::SetKeys { keys, proof })
                            }
                            CallContext::Collator => {
                                let keys =
                                    CollatorSessionKeys::from_str(keys).map_err(|e| match e {
                                        KeysError::MissingHex => CallError::MissingArgumentSilent,
                                        e => CallError::InvalidKeys(e),
                                    })?;
                                Ok(Self::SetSessionKeys { keys, proof })
                            }
                        }
                    }
                },
                "validate" => match args.split_once(' ') {
                    None => {
                        let commission = parse_percentage(args)?;
                        Ok(Self::Validate {
                            commission,
                            blocked: false,
                        })
                    }
                    Some((value, args)) => {
                        let commission = parse_percentage(value)?;
                        match args.split_once(' ') {
                            None => Err(CallError::UnknownOptional("blocked <yes|no>".to_string())),
                            Some((blocked, args)) => match blocked {
                                "blocked" => {
                                    let blocked = parse_boolean(args)?;
                                    Ok(Self::Validate {
                                        commission,
                                        blocked,
                                    })
                                }
                                _ => {
                                    Err(CallError::UnknownOptional("blocked <yes|no>".to_string()))
                                }
                            },
                        }
                    }
                },
                "update_bond" => match args.split_once(' ') {
                    None => {
                        let new_deposit = parse_standard_unit(args, decimals)?;
                        Ok(Self::UpdateBond {
                            new_deposit,
                            current_deposit: None,
                            max: None,
                        })
                    }
                    _ => Err(CallError::InvalidArgument(input.to_string())),
                },
                "add_validator" => Ok(Self::AddValidator {
                    stash: Some(parse_address(args)?),
                }),
                "remove_validator" => Ok(Self::RemoveValidator {
                    stash: Some(parse_address(args)?),
                }),
                "add_nominator" => Ok(Self::AddNominator {
                    stash: Some(parse_address(args)?),
                }),
                "remove_nominator" => Ok(Self::RemoveNominator {
                    stash: Some(parse_address(args)?),
                }),
                "add_collator" => Ok(Self::AddCollator {
                    stash: Some(parse_address(args)?),
                }),
                "remove_collator" => Ok(Self::RemoveCollator {
                    stash: Some(parse_address(args)?),
                }),
                "add_proxy_account" => Ok(Self::AddProxyAccount {
                    account: Some(parse_address(args)?),
                }),
                "remove_proxy_account" => Ok(Self::RemoveProxyAccount {
                    account: Some(parse_address(args)?),
                }),
                "take_candidate_slot" => match args.split_once(' ') {
                    None => Err(CallError::MissingArgumentSilent),
                    Some((deposit, target)) => {
                        let deposit = parse_standard_unit(deposit, decimals)?;
                        let target = AccountId32::from_str(target)
                            .map_err(|_| CallError::InvalidAddress(target.to_string()))?;
                        Ok(Self::TakeCandidateSlot { deposit, target })
                    }
                },
                _ => {
                    // Try matching custom commands that take arguments
                    // e.g. user typed "upgrade 1.2.3" -> matches cmd "/upgrade {version}"
                    custom_commands
                        .iter()
                        .find(|c| c.base_cmd() == command)
                        .map(|c| {
                            let values: Vec<&str> = args.split_whitespace().collect();
                            Self::Custom(c.with_args(&values))
                        })
                        .ok_or(CallError::InvalidArgument(input.to_string()))
                }
            },
        }
    }
}

impl Call {
    /// The address of the account to add, for the commands that add one.
    pub fn address(&self) -> Option<AccountId32> {
        match self {
            Self::AddValidator { stash }
            | Self::RemoveValidator { stash }
            | Self::AddNominator { stash }
            | Self::RemoveNominator { stash }
            | Self::AddCollator { stash }
            | Self::RemoveCollator { stash } => *stash,
            Self::AddProxyAccount { account } | Self::RemoveProxyAccount { account } => *account,
            _ => None,
        }
    }

    /// The command that adds the account with the `address`, when it adds one.
    pub fn with_address(self, address: AccountId32) -> Self {
        match self {
            Self::AddValidator { .. } => Self::AddValidator {
                stash: Some(address),
            },
            Self::RemoveValidator { .. } => Self::RemoveValidator {
                stash: Some(address),
            },
            Self::AddNominator { .. } => Self::AddNominator {
                stash: Some(address),
            },
            Self::RemoveNominator { .. } => Self::RemoveNominator {
                stash: Some(address),
            },
            Self::AddCollator { .. } => Self::AddCollator {
                stash: Some(address),
            },
            Self::RemoveCollator { .. } => Self::RemoveCollator {
                stash: Some(address),
            },
            Self::AddProxyAccount { .. } => Self::AddProxyAccount {
                account: Some(address),
            },
            Self::RemoveProxyAccount { .. } => Self::RemoveProxyAccount {
                account: Some(address),
            },
            call => call,
        }
    }
}

fn parse_address(address: &str) -> Result<AccountId32, CallError> {
    let address = address.trim();
    if address.is_empty() {
        return Err(CallError::MissingArgumentSilent);
    }
    AccountId32::from_str(address).map_err(|_| CallError::InvalidAddress(address.to_string()))
}

impl std::fmt::Display for Call {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bond { .. } => write!(f, "bond"),
            Self::BondExtra { .. } => write!(f, "bond_extra"),
            Self::Unbond { .. } => write!(f, "unbond"),
            Self::Rebond { .. } => write!(f, "rebond"),
            Self::WithdrawUnbonded { .. } => write!(f, "withdraw_unbonded"),
            Self::SetPayee { .. } => write!(f, "set_payee"),
            Self::Validate { .. } => write!(f, "validate"),
            Self::Chill => write!(f, "chill"),
            Self::Nominate { .. } => write!(f, "nominate"),
            Self::SetKeys { .. } => write!(f, "set_keys"),
            Self::PurgeKeys => write!(f, "purge_keys"),
            Self::SetSessionKeys { .. } => write!(f, "set_keys"),
            Self::PurgeSessionKeys => write!(f, "purge_keys"),
            Self::RegisterAsCandidate => write!(f, "register_as_candidate"),
            Self::LeaveIntent => write!(f, "leave_intent"),
            Self::UpdateBond { .. } => write!(f, "update_bond"),
            Self::TakeCandidateSlot { .. } => write!(f, "take_candidate_slot"),
            Self::Custom(custom) => write!(f, "{}", custom.base_cmd()),
            Self::ChainSpecs { .. } => write!(f, "chain_specs"),
            Self::Metadata { .. } => write!(f, "metadata"),
            Self::AddValidator { .. } => write!(f, "add_validator"),
            Self::RemoveValidator { .. } => write!(f, "remove_validator"),
            Self::AddNominator { .. } => write!(f, "add_nominator"),
            Self::RemoveNominator { .. } => write!(f, "remove_nominator"),
            Self::AddCollator { .. } => write!(f, "add_collator"),
            Self::RemoveCollator { .. } => write!(f, "remove_collator"),
            Self::AddProxyAccount { .. } => write!(f, "add_proxy_account"),
            Self::RemoveProxyAccount { .. } => write!(f, "remove_proxy_account"),
            Self::ResetTargets => write!(f, "reset_targets"),
        }
    }
}

impl ToDescription for Call {
    fn description(&self) -> String {
        match self {
            Self::Bond { max, .. } => format!(
                "Bond up to {} from your free balance",
                max.as_ref()
                    .map(|(_, description)| description.to_string())
                    .unwrap_or_default()
            ),
            Self::BondExtra { max, .. } => format!(
                "Bond extra funds, up to {} from your free balance",
                max.as_ref()
                    .map(|(_, description)| description.to_string())
                    .unwrap_or_default()
            )
            .to_string(),
            Self::Unbond { max, .. } => format!(
                "Unbond up to {} of your staked balance",
                max.as_ref()
                    .map(|(_, description)| description.to_string())
                    .unwrap_or_default()
            ),
            Self::Rebond { max, .. } => format!(
                "Rebond up to {} that is currently unlocking",
                max.as_ref()
                    .map(|(_, description)| description.to_string())
                    .unwrap_or_default()
            ),
            Self::WithdrawUnbonded { max } => {
                format!(
                    "Withdraw the {} that are fully unlocked",
                    max.as_ref()
                        .map(|(_, description)| description.to_string())
                        .unwrap_or_default()
                )
            }
            Self::SetPayee { .. } => "Set reward destination".to_string(),
            Self::Validate { .. } => {
                "Validate or change commission settings, or enable/disable nominations".to_string()
            }
            Self::Chill => "No intention to validate or nominate".to_string(),
            Self::Nominate { targets } => {
                let noun = if targets.len() == 1 { "target" } else { "targets" };
                format!("Nominate the {} {noun} selected", targets.len())
            }
            Self::SetKeys { .. } => {
                "Set session keys using the output of the `author_rotateKeysWithOwner` RPC call"
                    .to_string()
            }
            Self::PurgeKeys => "Remove the validator's session keys".to_string(),
            Self::SetSessionKeys { .. } => "Set the collator session keys using the output of the `author_rotateKeysWithOwner` RPC call".to_string(),
            Self::PurgeSessionKeys => "Remove the collator's session key".to_string(),
            Self::RegisterAsCandidate => {
                "Register as a collator candidate, using registered session key".to_string()
            }
            Self::LeaveIntent => "Deregister as a collator candidate".to_string(),
            Self::UpdateBond { max, current_deposit,.. } => {
                format!(
                    "Update your current deposit of {} by up to {} from your free balance",
                    current_deposit.as_ref()
                        .map(|(_, description)| description.to_string())
                        .unwrap_or_default(),
                    max.as_ref()
                        .map(|(_, description)| description.to_string())
                        .unwrap_or_default(),
                )
            }
            Self::TakeCandidateSlot { .. } => "Bid for a candidate slot with a deposit".to_string(),
            Self::Custom(custom) => custom.to_string(),
            Self::ChainSpecs { chain_name } => {
                format!("Display the chain-specs QR code for the {} chain", chain_name)
            }
            Self::Metadata { chain_name } => {
                format!("Display the metadata QR code for the {} chain", chain_name)
            }
            Self::AddValidator { .. } => {
                "Add a validator stash account".to_string()
            }
            Self::RemoveValidator { stash: None } => {
                "Unpin a validator stash account".to_string()
            }
            Self::RemoveValidator { .. } => {
                "Unpin the selected validator stash account".to_string()
            }
            Self::AddNominator { .. } => {
                "Add a nominator stash account".to_string()
            }
            Self::RemoveNominator { stash: None } => {
                "Unpin a nominator stash account".to_string()
            }
            Self::RemoveNominator { .. } => {
                "Unpin the selected nominator stash account".to_string()
            }
            Self::AddCollator { .. } => {
                "Add a collator stash account".to_string()
            }
            Self::RemoveCollator { stash: None } => {
                "Unpin a collator stash account".to_string()
            }
            Self::RemoveCollator { .. } => {
                "Unpin the selected collator stash account".to_string()
            }
            Self::AddProxyAccount { .. } => {
                "Add a proxy account to manage operations on behalf of the stash".to_string()
            }
            Self::RemoveProxyAccount { account: None } => {
                "Unpin a proxy account".to_string()
            }
            Self::RemoveProxyAccount { .. } => {
                "Unpin the selected proxy account".to_string()
            }
            Self::ResetTargets => "Discard the targets drafted".to_string(),
        }
    }
}

impl ToPlaceholder for Call {
    fn placeholder(&self) -> String {
        match self {
            Self::Bond { .. } => {
                "bond <value-in-standard-units> [payee <staked|stash|none|account <address>>]"
                    .to_string()
            }
            Self::BondExtra { .. } => "bond_extra <value-in-standard-units>".to_string(),
            Self::Unbond { .. } => "unbond <value-in-standard-units>".to_string(),
            Self::Rebond { .. } => "rebond <value-in-standard-units>".to_string(),
            Self::WithdrawUnbonded { .. } => "withdraw_unbonded".to_string(),
            Self::SetPayee { .. } => "set_payee <staked|stash|none|account <address>>".to_string(),
            Self::Validate { .. } => {
                "validate <value-in-percentage> [blocked <yes|no>]".to_string()
            }
            Self::Chill => "chill".to_string(),
            Self::Nominate { .. } => "nominate".to_string(),
            Self::SetKeys { .. } => "set_keys <hex-session-keys> <hex-proof>".to_string(),
            Self::PurgeKeys => "purge_keys".to_string(),
            Self::SetSessionKeys { .. } => "set_keys <hex-keys> <hex-proof>".to_string(),
            Self::PurgeSessionKeys => "purge_keys".to_string(),
            Self::RegisterAsCandidate => "register_as_candidate".to_string(),
            Self::LeaveIntent => "leave_intent".to_string(),
            Self::UpdateBond { .. } => "update_bond <new-deposit-in-standard-units>".to_string(),
            Self::TakeCandidateSlot { .. } => {
                "take_candidate_slot <value-in-standard-units> <target-address>".to_string()
            }
            Self::Custom(custom) => custom.placeholder(),
            Self::ChainSpecs { .. } => "chain_specs".to_string(),
            Self::Metadata { .. } => "metadata".to_string(),
            Self::AddValidator { .. } => "add_validator [<address>]".to_string(),
            Self::RemoveValidator { stash: None } => "remove_validator [<address>]".to_string(),
            Self::RemoveValidator { .. } => "remove_validator".to_string(),
            Self::AddNominator { .. } => "add_nominator [<address>]".to_string(),
            Self::RemoveNominator { stash: None } => "remove_nominator [<address>]".to_string(),
            Self::RemoveNominator { .. } => "remove_nominator".to_string(),
            Self::AddCollator { .. } => "add_collator [<address>]".to_string(),
            Self::RemoveCollator { stash: None } => "remove_collator [<address>]".to_string(),
            Self::RemoveCollator { .. } => "remove_collator".to_string(),
            Self::AddProxyAccount { .. } => "add_proxy_account [<address>]".to_string(),
            Self::RemoveProxyAccount { account: None } => {
                "remove_proxy_account [<address>]".to_string()
            }
            Self::RemoveProxyAccount { .. } => "remove_proxy_account".to_string(),
            Self::ResetTargets => "reset_targets".to_string(),
        }
    }
}

impl ToMethod for Call {
    fn to_method(&self) -> String {
        match self {
            Self::Bond { amount, payee, .. } => format!("staking.bond {amount} payee {payee}"),
            Self::BondExtra { amount, .. } => format!("staking.bond_extra {amount}"),
            Self::Unbond { amount, .. } => format!("staking.unbond {amount}"),
            Self::Rebond { amount, .. } => format!("staking.rebond {amount}"),
            Self::WithdrawUnbonded { .. } => "staking.withdraw_unbonded".to_string(),
            Self::SetPayee { payee } => format!("staking.set_payee {payee}"),
            Self::Validate {
                commission,
                blocked,
            } => format!(
                "staking.validate {} blocked {blocked}",
                commission.deconstruct()
            ),
            Self::Chill => "staking.chill".to_string(),
            Self::Nominate { targets } => format!("staking.nominate {} targets", targets.len()),
            Self::SetKeys { keys, proof } => {
                format!("staking_rc_client.set_keys {keys} {proof}")
            }
            Self::PurgeKeys => "staking_rc_client.purge_keys".to_string(),
            Self::SetSessionKeys { keys, proof } => {
                format!("session.set_keys {keys} {proof}")
            }
            Self::PurgeSessionKeys => "session.purge_keys".to_string(),
            Self::RegisterAsCandidate => "collator_selection.register_as_candidate".to_string(),
            Self::LeaveIntent => "collator_selection.leave_intent".to_string(),
            Self::UpdateBond { new_deposit, .. } => {
                format!("collator_selection.update_bond {new_deposit}")
            }
            Self::TakeCandidateSlot { deposit, target } => {
                format!("collator_selection.take_candidate_slot {deposit} {target}")
            }
            Self::Custom(custom) => format!("custom.{}", custom.cmd()),
            Self::ChainSpecs { .. } => "chain_specs".to_string(),
            Self::Metadata { .. } => "metadata".to_string(),
            Self::AddValidator { .. } => "add_validator".to_string(),
            Self::RemoveValidator { .. } => "remove_validator".to_string(),
            Self::AddNominator { .. } => "add_nominator".to_string(),
            Self::RemoveNominator { .. } => "remove_nominator".to_string(),
            Self::AddCollator { .. } => "add_collator".to_string(),
            Self::RemoveCollator { .. } => "remove_collator".to_string(),
            Self::AddProxyAccount { .. } => "add_proxy_account".to_string(),
            Self::RemoveProxyAccount { .. } => "remove_proxy_account".to_string(),
            Self::ResetTargets => "reset_targets".to_string(),
        }
    }
}

impl ToJson for Call {
    fn to_json(&self) -> String {
        serde_json::to_string(&self).unwrap_or_default()
    }
}

impl ToHex for Call {
    fn to_hex(&self) -> String {
        to_hex(self.to_string().as_bytes())
    }
}

impl AsBytes for Call {
    fn as_bytes(&self) -> Vec<u8> {
        self.to_string().as_bytes().to_vec()
    }
}

// Helper functions
fn parse_standard_unit(value: &str, decimals: u32) -> Result<u128, CallError> {
    match value.split_once('.') {
        None => {
            if value.is_empty() {
                return Err(CallError::MissingArgumentSilent);
            }
            let value = value
                .parse::<u128>()
                .map_err(|_| CallError::InvalidAmount(value.to_string()))?;
            Ok(value * 10u128.pow(decimals))
        }
        Some((integer, fractional)) => {
            let integer_part = integer
                .parse::<u128>()
                .map_err(|_| CallError::InvalidAmount(value.to_string()))?;

            if fractional.len() > decimals as usize {
                return Err(CallError::InvalidAmount(format!(
                    "Invalid fractional part (max {})",
                    decimals
                )));
            }

            // Pad with zeros
            let fractional_padded = format!("{:0<width$}", fractional, width = decimals as usize);

            let fractional_part = fractional_padded
                .parse::<u128>()
                .map_err(|e| CallError::InvalidAmount(format!("Invalid fractional part {}", e)))?;

            Ok(integer_part * 10u128.pow(decimals) + fractional_part)
        }
    }
}

fn parse_percentage(value: &str) -> Result<Perbill, CallError> {
    if value.is_empty() {
        return Err(CallError::MissingArgumentSilent);
    }

    let percent_value = value
        .trim()
        .parse::<f64>()
        .map_err(|_| CallError::InvalidPercentage(value.to_string()))?;

    // Validate range
    if !(0.0..=100.0).contains(&percent_value) {
        return Err(CallError::InvalidPercentageRange(percent_value.to_string()));
    }

    // Convert percentage to fraction of 1 billion (Perbill's base)
    // 22.5% = 0.225 = 225_000_000 / 1_000_000_000
    let parts = (percent_value * 10_000_000.0).round() as u32;

    Ok(Perbill::from_parts(parts))
}

fn parse_boolean(value: &str) -> Result<bool, CallError> {
    match value.trim().to_lowercase().as_str() {
        "yes" => Ok(true),
        "no" => Ok(false),
        _ => Err(CallError::InvalidArgument(
            "expected 'yes' or 'no'".to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_standard_unit_integer_only() {
        // Test whole numbers without decimal points
        assert_eq!(parse_standard_unit("1", 10).unwrap(), 10_000_000_000);
        assert_eq!(parse_standard_unit("100", 10).unwrap(), 1_000_000_000_000);
        assert_eq!(parse_standard_unit("0", 10).unwrap(), 0);
        assert_eq!(parse_standard_unit("999", 12).unwrap(), 999_000_000_000_000);
        assert_eq!(parse_standard_unit("100", 0).unwrap(), 100);
    }

    #[test]
    fn test_parse_standard_unit_with_decimals() {
        // Test with decimal points - standard cases
        assert_eq!(parse_standard_unit("1.5", 10).unwrap(), 15_000_000_000);
        assert_eq!(parse_standard_unit("0.1", 10).unwrap(), 1_000_000_000);
        assert_eq!(parse_standard_unit("10.25", 10).unwrap(), 102_500_000_000);
        assert_eq!(
            parse_standard_unit("100.123", 10).unwrap(),
            1_001_230_000_000
        );
    }

    #[test]
    fn test_parse_percentage() {
        assert_eq!(parse_percentage("0").unwrap().deconstruct(), 0);
        assert_eq!(parse_percentage("1").unwrap().deconstruct(), 10_000_000);
        assert_eq!(parse_percentage("22.5").unwrap().deconstruct(), 225_000_000);
        assert_eq!(parse_percentage("50").unwrap().deconstruct(), 500_000_000);
        assert_eq!(
            parse_percentage("100").unwrap().deconstruct(),
            1_000_000_000
        );
    }
}
