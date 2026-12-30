use crate::bridge::{
    dispatch::dispatch_response_action, RuntimeCaller, RuntimeFetcher, RuntimeProcessor,
};
use futures::{stream, stream::StreamExt, Future};
use subxt::{
    client::OnlineClientAtBlockImpl,
    events::Events,
    extrinsics::Extrinsics,
    tx::{TransactionInBlock, TransactionProgress, TransactionStatus},
    utils::AccountId32,
    OnlineClient, OnlineClientAtBlock,
};
use subxt_signer::sr25519::Keypair;
use suno_actions::{Action, SystemAction, TxAction};
use suno_config::{CustomConfig, SupportedRuntime};
use suno_error::{Error, ResultExt};
use suno_primitives::{AccountKey, Response};
use tokio::sync::mpsc::UnboundedSender;
use tracing::error;

/// Default spawner for making asynchronous fetch requests.
struct DefaultSpawner {
    api: OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: UnboundedSender<Action>,
}

impl DefaultSpawner {
    fn new(
        api: &OnlineClientAtBlock<CustomConfig>,
        runtime: SupportedRuntime,
        tx: &UnboundedSender<Action>,
    ) -> Self {
        Self {
            api: api.clone(),
            runtime,
            tx: tx.clone(),
        }
    }

    fn spawn<F, Fut>(self, fetch_fn: F)
    where
        F: Fn(OnlineClientAtBlock<CustomConfig>) -> Fut + Send + 'static,
        Fut: Future<Output = Result<Response, Error>> + Send,
    {
        let Self { api, runtime, tx } = self;

        tokio::spawn(async move {
            let result = fetch_fn(api).await;
            match result {
                Ok(response) => {
                    if let Err(e) = dispatch_response_action(response, runtime, &tx) {
                        let _ = tx.send(Action::System(SystemAction::Error(format!(
                            "Dispatch error: {}",
                            e
                        ))));
                    }
                }
                Err(e) => {
                    let _ = tx.send(Action::System(SystemAction::Error(format!(
                        "Fetch error: {}",
                        e
                    ))));
                }
            }
        });
    }
}

/// Validator spawner for making asynchronous fetch requests.
struct ValidatorSpawner {
    api: OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: Vec<AccountKey>,
    tx: UnboundedSender<Action>,
}

impl ValidatorSpawner {
    fn new(
        api: &OnlineClientAtBlock<CustomConfig>,
        runtime: SupportedRuntime,
        validator_keys: &[AccountKey],
        tx: &UnboundedSender<Action>,
    ) -> Self {
        Self {
            api: api.clone(),
            runtime,
            validator_keys: validator_keys.to_vec(),
            tx: tx.clone(),
        }
    }

    fn spawn_unordered<F, Fut>(self, fetch_fn: F, n: usize)
    where
        F: Fn(OnlineClientAtBlock<CustomConfig>, AccountId32) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Response, Error>> + Send,
    {
        let Self {
            api,
            runtime,
            validator_keys,
            tx,
        } = self;

        tokio::spawn(async move {
            let mut stream = stream::iter(validator_keys)
                .map(|key| {
                    let api = api.clone();
                    let stash = key.stash();
                    fetch_fn(api, stash)
                })
                .buffer_unordered(n);

            while let Some(result) = stream.next().await {
                match result {
                    Ok(response) => {
                        if let Err(e) = dispatch_response_action(response, runtime, &tx) {
                            let _ = tx.send(Action::System(SystemAction::Error(format!(
                                "Dispatch error: {}",
                                e
                            ))));
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Action::System(SystemAction::Error(format!(
                            "Fetch error: {}",
                            e
                        ))));
                    }
                }
            }
        });
    }

    fn spawn_unordered_multi<F, Fut>(self, fetch_fn: F, n: usize)
    where
        F: Fn(OnlineClientAtBlock<CustomConfig>, AccountId32) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Vec<Response>, Error>> + Send,
    {
        let Self {
            api,
            runtime,
            validator_keys,
            tx,
        } = self;

        tokio::spawn(async move {
            let mut stream = stream::iter(validator_keys)
                .map(|key| {
                    let api = api.clone();
                    let stash = key.stash();
                    fetch_fn(api, stash)
                })
                .buffer_unordered(n);

            while let Some(result) = stream.next().await {
                match result {
                    Ok(responses) => {
                        for response in responses {
                            if let Err(e) = dispatch_response_action(response, runtime, &tx) {
                                let _ = tx.send(Action::System(SystemAction::Error(format!(
                                    "Dispatch error: {}",
                                    e
                                ))));
                            }
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Action::System(SystemAction::Error(format!(
                            "Fetch error: {}",
                            e
                        ))));
                    }
                }
            }
        });
    }

    fn spawn_batch<F, Fut>(self, fetch_fn: F)
    where
        F: Fn(OnlineClientAtBlock<CustomConfig>, Vec<AccountKey>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Vec<Response>, Error>> + Send,
    {
        if self.validator_keys.is_empty() {
            return;
        }

        let Self {
            api,
            runtime,
            validator_keys,
            tx,
        } = self;

        tokio::spawn(async move {
            let result = fetch_fn(api, validator_keys).await;

            match result {
                Ok(responses) => {
                    for response in responses {
                        if let Err(e) = dispatch_response_action(response, runtime, &tx) {
                            let _ = tx.send(Action::System(SystemAction::Error(format!(
                                "Dispatch error: {}",
                                e
                            ))));
                        }
                    }
                }
                Err(e) => {
                    let _ = tx.send(Action::System(SystemAction::Error(format!(
                        "Fetch error: {}",
                        e
                    ))));
                }
            }
        });
    }
}
// ----
// General chain fetcher tasks
// ----

/// How many keys, validators or collators, are fetched in parallel.
const DEFAULT_CONCURRENCY: usize = 4;

/// This is higher than `DEFAULT_CONCURRENCY` so that identities are fetched faster
/// in parallel than other data.
const IDENTITY_CONCURRENCY: usize = 8;

pub fn spawn_fetch_era_data(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_era_data(&api).await });
}

pub fn spawn_fetch_epoch_data(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_epoch_data(&api).await });
}

pub fn spawn_fetch_total_staked(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    era_index: u32,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_total_staked(&api, era_index).await });
}

pub fn spawn_fetch_active_validators_count(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    era_index: u32,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx).spawn(move |api| async move {
        runtime.fetch_active_validators_count(&api, era_index).await
    });
}

pub fn spawn_fetch_active_nominators_count(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    era_index: u32,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx).spawn(move |api| async move {
        runtime.fetch_active_nominators_count(&api, era_index).await
    });
}

pub fn spawn_fetch_total_validators_count(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_total_validators_count(&api).await });
}

pub fn spawn_fetch_aura_authorities(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_aura_authorities(&api).await });
}

/// Fetches the on-chain sets that make up a system chain's collators: the Aura authorities, the
/// session validators, the invulnerables and the candidates. They change with the session, so
/// they are fetched when the chain connects and on every new session.
pub fn spawn_fetch_collator_sets(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    spawn_fetch_aura_authorities(api, runtime, tx);
    spawn_fetch_session_validators(api, runtime, tx);
    spawn_fetch_invulnerables(api, runtime, tx);
    spawn_fetch_candidate_list(api, runtime, tx);
}

pub fn spawn_fetch_all_validators(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_all_validators(&api).await });
}

pub fn spawn_fetch_session_validators(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_session_validators(&api).await });
}

pub fn spawn_fetch_invulnerables(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_invulnerables(&api).await });
}

pub fn spawn_fetch_candidate_list(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_candidate_list(&api).await });
}

pub fn spawn_fetch_collators_last_authored_block(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    collator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, collator_keys, tx).spawn_unordered(
        move |api, stash| async move {
            runtime
                .fetch_collator_last_authored_block(&api, &stash)
                .await
        },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_collators_identity(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    collator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, collator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_collator_identity(&api, &stash).await },
        IDENTITY_CONCURRENCY,
    );
}

pub fn spawn_fetch_collators_queued_keys(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    collator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, collator_keys, tx).spawn_batch(move |api, ck| async move {
        runtime.fetch_collators_queued_keys(&api, &ck).await
    });
}

pub fn spawn_fetch_collators_next_keys(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    collator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, collator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_collator_next_keys(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_slot_duration(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_slot_duration(&api).await });
}

pub fn spawn_fetch_nominations_quota(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_nominations_quota(&api).await });
}

pub fn spawn_fetch_session_index(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_session_index(&api).await });
}

pub fn spawn_fetch_total_nominators_count(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    DefaultSpawner::new(api, runtime, tx)
        .spawn(move |api| async move { runtime.fetch_total_nominators_count(&api).await });
}

// ----
// Collator spawners grouped by task
// ----

/// Fetches the session keys of the collators: the ones queued for the next session and the
/// next ones. Both change with the session, so they are fetched when the chain connects and
/// on every new session.
pub fn spawn_fetch_collators_session_keys(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    collator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    spawn_fetch_collators_queued_keys(api, runtime, collator_keys, tx);
    spawn_fetch_collators_next_keys(api, runtime, collator_keys, tx);
}

pub fn spawn_fetch_collators_proxy_status(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    collator_keys: &[AccountKey],
    proxies: &[AccountId32],
    tx: &UnboundedSender<Action>,
) {
    for proxy in proxies {
        let proxy = *proxy;
        ValidatorSpawner::new(api, runtime, collator_keys, tx).spawn_unordered_multi(
            move |api, stash| async move {
                runtime
                    .fetch_and_validate_collators_proxy_account(&api, &stash, &proxy)
                    .await
            },
            DEFAULT_CONCURRENCY,
        );
    }
}

/// Fetches what a system chain holds about its collators once it is connected: the proxy status
/// of the collators, the slot duration, the session index and the collator sets.
pub fn spawn_fetch_collators_on_connect(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    collator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    spawn_fetch_slot_duration(api, runtime, tx);
    spawn_fetch_session_index(api, runtime, tx);
    spawn_fetch_collator_sets(api, runtime, tx);

    spawn_fetch_collators_proxy_status(
        api,
        runtime,
        collator_keys,
        &runtime.signer_account_ids(),
        tx,
    );
}

/// Fetches what a system chain holds about its collators whenever its session changes: the
/// collator sets and the session keys of the collators.
pub fn spawn_fetch_collators_on_session(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    collator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    spawn_fetch_collator_sets(api, runtime, tx);
    spawn_fetch_collators_session_keys(api, runtime, collator_keys, tx);
}

// ----
// Validator fetcher tasks
// ----
//
pub fn spawn_fetch_validators_era_points(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    era_index: u32,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_batch(
        move |api, vk| async move {
            runtime
                .fetch_validators_era_points(&api, era_index, &vk)
                .await
        },
    );
}

pub fn spawn_fetch_validators_authority_status(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_batch(
        move |api, vk| async move { runtime.fetch_validators_authority_status(&api, &vk).await },
    );
}

pub fn spawn_fetch_validators_queued_keys(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_batch(
        move |api, vk| async move { runtime.fetch_validators_queued_keys(&api, &vk).await },
    );
}

pub fn spawn_fetch_validators_stake_overview(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    era_index: u32,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move {
            runtime.fetch_stake_overview(&api, era_index, &stash).await
        },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_validators_staking_ledger(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_stake_ledger(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_validators_points(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_validator_points(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_validators_prefs(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    era_index: u32,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move {
            runtime.fetch_validator_prefs(&api, era_index, &stash).await
        },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_validators_prefs_next(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_validator_prefs_next(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_validators_payee(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_validator_payee(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_validators_next_keys(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_validator_next_keys(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_validators_identity(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_validator_identity(&api, &stash).await },
        IDENTITY_CONCURRENCY,
    );
}

pub fn spawn_fetch_validators_proxy_status(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    proxies: &[AccountId32],
    tx: &UnboundedSender<Action>,
) {
    for proxy in proxies {
        let proxy = *proxy;
        ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered_multi(
            move |api, stash| async move {
                runtime
                    .fetch_and_validate_validators_proxy_account(&api, &stash, &proxy)
                    .await
            },
            DEFAULT_CONCURRENCY,
        );
    }
}

pub fn spawn_fetch_validators_account_balance(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_validators_account_balance(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_collators_account_balance(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, validator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_collators_account_balance(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

// ----
// Validator spawners grouped by task
// ----

/// Fetches the session keys of the validators: the ones queued for the next session and the
/// next ones. Both change with the session, so they are fetched when the chain connects and
/// on every new session.
pub fn spawn_fetch_validators_session_keys(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    validator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    spawn_fetch_validators_queued_keys(api, runtime, validator_keys, tx);
    spawn_fetch_validators_next_keys(api, runtime, validator_keys, tx);
}

/// Fetches the totals of validators and of nominators of an Asset Hub.
pub fn spawn_fetch_validators_totals(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) {
    spawn_fetch_total_validators_count(api, runtime, tx);
    spawn_fetch_total_nominators_count(api, runtime, tx);
}

/// Fetches what an Asset Hub holds about the validators once it is connected: all the validators,
/// when they are all listed, the era, the totals, and the data of the tracked validators: the
/// next prefs, the staking ledger, the payee, the balance and the proxy status.
pub fn spawn_fetch_validators_on_connect(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    tracked_validator_keys: &[AccountKey],
    is_all_validators_visible: bool,
    tx: &UnboundedSender<Action>,
) {
    if is_all_validators_visible {
        spawn_fetch_all_validators(api, runtime, tx);
    }

    spawn_fetch_era_data(api, runtime, tx);
    spawn_fetch_validators_totals(api, runtime, tx);

    spawn_fetch_validators_prefs_next(api, runtime, tracked_validator_keys, tx);
    spawn_fetch_validators_staking_ledger(api, runtime, tracked_validator_keys, tx);
    spawn_fetch_validators_payee(api, runtime, tracked_validator_keys, tx);
    spawn_fetch_validators_account_balance(api, runtime, tracked_validator_keys, tx);

    spawn_fetch_validators_proxy_status(
        api,
        runtime,
        tracked_validator_keys,
        &runtime.signer_account_ids(),
        tx,
    );
}

/// Fetches what an Asset Hub holds about the validators whenever the era changes: all the
/// validators, when they are all listed, the counts and the total staked of the era, the prefs of
/// the tracked validators, and the stake overview and the era points of the tracked and visible
/// ones.
pub fn spawn_fetch_validators_on_era(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    era_index: u32,
    tracked_validator_keys: &[AccountKey],
    tracked_and_visible_validator_keys: &[AccountKey],
    is_all_validators_visible: bool,
    tx: &UnboundedSender<Action>,
) {
    if is_all_validators_visible {
        spawn_fetch_all_validators(api, runtime, tx);
    }

    spawn_fetch_active_validators_count(api, runtime, era_index, tx);
    spawn_fetch_active_nominators_count(api, runtime, era_index, tx);
    spawn_fetch_total_staked(api, runtime, era_index, tx);

    spawn_fetch_validators_prefs(api, runtime, era_index, tracked_validator_keys, tx);
    spawn_fetch_validators_stake_overview(
        api,
        runtime,
        era_index,
        tracked_and_visible_validator_keys,
        tx,
    );
    spawn_fetch_validators_era_points(
        api,
        runtime,
        era_index,
        tracked_and_visible_validator_keys,
        tx,
    );
}

// ----
// Nominators spawners grouped by task
// ----

pub fn spawn_fetch_nominators_nominations(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    nominator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, nominator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_nominations(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_nominators_staking_ledger(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    nominator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, nominator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_nominator_stake_ledger(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_nominators_payee(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    nominator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, nominator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_nominator_payee(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_nominators_account_balance(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    nominator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, nominator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_nominators_account_balance(&api, &stash).await },
        DEFAULT_CONCURRENCY,
    );
}

pub fn spawn_fetch_nominators_proxy_status(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    nominator_keys: &[AccountKey],
    proxies: &[AccountId32],
    tx: &UnboundedSender<Action>,
) {
    for proxy in proxies {
        let proxy = *proxy;
        ValidatorSpawner::new(api, runtime, nominator_keys, tx).spawn_unordered_multi(
            move |api, stash| async move {
                runtime
                    .fetch_and_validate_nominators_proxy_account(&api, &stash, &proxy)
                    .await
            },
            DEFAULT_CONCURRENCY,
        );
    }
}

pub fn spawn_fetch_nominators_identity(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    nominator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    ValidatorSpawner::new(api, runtime, nominator_keys, tx).spawn_unordered(
        move |api, stash| async move { runtime.fetch_nominator_identity(&api, &stash).await },
        IDENTITY_CONCURRENCY,
    );
}

/// Fetches what an Asset Hub holds about the tracked nominators once it is connected: the
/// validators they nominate, the staking ledger, the payee and the proxy status.
pub fn spawn_fetch_nominators_on_connect(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    nominator_keys: &[AccountKey],
    tx: &UnboundedSender<Action>,
) {
    spawn_fetch_nominators_nominations(api, runtime, nominator_keys, tx);
    spawn_fetch_nominators_staking_ledger(api, runtime, nominator_keys, tx);
    spawn_fetch_nominators_payee(api, runtime, nominator_keys, tx);
    spawn_fetch_nominators_account_balance(api, runtime, nominator_keys, tx);

    spawn_fetch_nominators_proxy_status(
        api,
        runtime,
        nominator_keys,
        &runtime.signer_account_ids(),
        tx,
    );
}

// ----
// Caller tasks
// ----
pub fn spawn_sign_and_submit_call_data(
    api: &OnlineClient<CustomConfig>,
    runtime: SupportedRuntime,
    signer: &Keypair,
    call_data: &[u8],
    tx: &UnboundedSender<Action>,
) {
    let api = api.clone();
    let tx = tx.clone();
    let signer = signer.clone();
    let call_data = call_data.to_owned();

    let _ = tx.send(Action::Transaction(TxAction::Processing));

    tokio::spawn(async move {
        let result = runtime
            .sign_and_submit_call_data(&api, &signer, &call_data)
            .await;
        match result {
            Ok(response) => {
                if let Err(e) = dispatch_response_action(response, runtime, &tx) {
                    let _ = tx.send(Action::System(SystemAction::Error(format!(
                        "Dispatch error: {}",
                        e
                    ))));
                }
            }
            Err(e) => {
                let _ = tx.send(Action::System(SystemAction::Error(format!(
                    "Signing error: {}",
                    e
                ))));
            }
        }
    });
}

pub fn spawn_submit_call_data_with_signature(
    api: &OnlineClient<CustomConfig>,
    runtime: SupportedRuntime,
    signer: &AccountId32,
    call_data: &[u8],
    signature: &[u8],
    tx: &UnboundedSender<Action>,
) {
    let api = api.clone();
    let tx = tx.clone();
    let signer = *signer;
    let call_data = call_data.to_owned();
    let signature = signature.to_owned();

    let _ = tx.send(Action::Transaction(TxAction::Processing));

    tokio::spawn(async move {
        let result = runtime
            .submit_call_data_with_signature(&api, &signer, &call_data, &signature)
            .await;
        match result {
            Ok(response) => {
                if let Err(e) = dispatch_response_action(response, runtime, &tx) {
                    let _ = tx.send(Action::System(SystemAction::Error(format!(
                        "Dispatch error: {}",
                        e
                    ))));
                }
            }
            Err(e) => {
                let _ = tx.send(Action::System(SystemAction::Error(format!(
                    "Signing error: {}",
                    e
                ))));
            }
        }
    });
}

// pub fn spawn_submit_transaction(
//     api: &OnlineClient<CustomConfig>,
//     runtime: SupportedRuntime,
//     signed_tx: String,
//     tx: &UnboundedSender<Action>,
// ) {
//     let api = api.clone();
//     let tx = tx.clone();
//     let signed_tx = signed_tx.clone();

//     let _ = tx.send(Action::Transaction(TxAction::Processing));

//     tokio::spawn(async move {
//         let result = runtime.submit_transaction(&api, signed_tx).await;
//         match result {
//             Ok(response) => {
//                 if let Err(e) = dispatch_response_action(response, runtime, &tx) {
//                     let _ = tx.send(Action::System(SystemAction::Error(format!(
//                         "Dispatch error: {}",
//                         e
//                     ))));
//                 }
//             }
//             Err(e) => {
//                 let _ = tx.send(Action::System(SystemAction::Error(format!(
//                     "Signing error: {}",
//                     e
//                 ))));
//             }
//         }
//     });
// }

// ----
// Processor tasks
// ----
pub fn spawn_process_transaction_progress(
    runtime: SupportedRuntime,
    progress: TransactionProgress<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    tx: &UnboundedSender<Action>,
) {
    let mut progress = progress;
    let tx = tx.clone();
    tokio::spawn(async move {
        if let Err(e) = process_transaction_progress(runtime, &mut progress, &tx).await {
            let _ = tx.send(Action::System(SystemAction::Error(format!(
                "Transaction error: {}",
                e
            ))));
        }
    });
}

async fn process_transaction_progress(
    runtime: SupportedRuntime,
    progress: &mut TransactionProgress<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    tx: &UnboundedSender<Action>,
) -> Result<(), Error> {
    while let Some(status) = progress.next().await {
        let response = match status.boxed()? {
            TransactionStatus::Validated => Response::TxValidated,
            TransactionStatus::Broadcasted => Response::TxBroadcasted,
            TransactionStatus::NoLongerInBestBlock => Response::TxNoLongerInBestBlock,
            TransactionStatus::InBestBlock(in_block) => {
                let block_hash = in_block.block_hash();
                runtime.log_block_hash_explorer(block_hash);
                Response::TxInBestBlock(block_hash)
            }
            TransactionStatus::InFinalizedBlock(in_block) => {
                let block_hash = in_block.block_hash();
                spawn_process_transaction_wait_for_success(runtime, in_block, tx);
                Response::TxInFinalizedBlock(block_hash)
            }
            TransactionStatus::Error { message } => Response::TxError(message),
            TransactionStatus::Invalid { message } => Response::TxError(message),
            TransactionStatus::Dropped { message } => Response::TxError(message),
        };
        if let Err(e) = dispatch_response_action(response, runtime, tx) {
            let _ = tx.send(Action::System(SystemAction::Error(format!(
                "Dispatch error: {}",
                e
            ))));
        }
    }
    Ok(())
}

fn spawn_process_transaction_wait_for_success(
    runtime: SupportedRuntime,
    in_block: TransactionInBlock<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    tx: &UnboundedSender<Action>,
) {
    let mut in_block = in_block;
    let tx = tx.clone();
    tokio::spawn(async move {
        if let Err(e) = process_transaction_wait_for_success(runtime, &mut in_block, &tx).await {
            let _ = tx.send(Action::System(SystemAction::Error(format!(
                "Transaction wait error: {}",
                e
            ))));
        }
    });
}

async fn process_transaction_wait_for_success(
    runtime: SupportedRuntime,
    in_block: &mut TransactionInBlock<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    tx: &UnboundedSender<Action>,
) -> Result<(), Error> {
    match in_block.wait_for_success().await {
        Ok(events) => {
            let result = runtime.process_transaction_events(events);

            match result {
                Ok(responses) => {
                    for response in responses {
                        if let Err(e) = dispatch_response_action(response, runtime, tx) {
                            let _ = tx.send(Action::System(SystemAction::Error(format!(
                                "Dispatch error: {}",
                                e
                            ))));
                        }
                    }
                }
                Err(e) => {
                    let _ = tx.send(Action::System(SystemAction::Error(format!(
                        "Process transaction error: {}",
                        e
                    ))));
                }
            }
        }
        Err(e) => {
            error!("Transaction failed: {:?}", e);
            let _ = tx.send(Action::Transaction(TxAction::Error(
                "transaction failed".to_string(),
            )));
        }
    }
    Ok(())
}

pub fn spawn_process_runtime_events(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    events: Events<CustomConfig>,
    tx: &UnboundedSender<Action>,
) {
    let api = api.clone();
    let tx = tx.clone();

    tokio::spawn(async move {
        let result = runtime.process_runtime_events(&api, events).await;
        match result {
            Ok(responses) => {
                for response in responses {
                    if let Err(e) = dispatch_response_action(response, runtime, &tx) {
                        let _ = tx.send(Action::System(SystemAction::Error(format!(
                            "Dispatch error: {}",
                            e
                        ))));
                    }
                }
            }
            Err(e) => {
                let _ = tx.send(Action::System(SystemAction::Error(format!(
                    "Fetch error: {}",
                    e
                ))));
            }
        }
    });
}

pub fn spawn_process_block_extrinsics(
    api: &OnlineClientAtBlock<CustomConfig>,
    runtime: SupportedRuntime,
    extrinsics: Extrinsics<'_, CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    tx: &UnboundedSender<Action>,
) {
    let api = api.clone();
    let extrinsics = extrinsics.into_owned();
    let tx = tx.clone();

    tokio::spawn(async move {
        let result = runtime.process_block_extrinsics(&api, extrinsics).await;
        match result {
            Ok(responses) => {
                for response in responses {
                    if let Err(e) = dispatch_response_action(response, runtime, &tx) {
                        let _ = tx.send(Action::System(SystemAction::Error(format!(
                            "Dispatch error: {}",
                            e
                        ))));
                    }
                }
            }
            Err(e) => {
                let _ = tx.send(Action::System(SystemAction::Error(format!(
                    "Fetch error: {}",
                    e
                ))));
            }
        }
    });
}
