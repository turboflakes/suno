use crate::bridge::sync::spawn_process_transaction_progress;
use suno_actions::{
    Action, ChainAction, CollatorAction, NominatorAction, TxAction, ValidatorAction,
};
use suno_config::SupportedRuntime;
use suno_error::{Error, ResultExt};
use suno_primitives::{proxy::ProxyKey, AccountKey, Response};
use tokio::sync::mpsc::UnboundedSender;
use tracing::{debug, warn};

pub fn dispatch_response_action(
    response: Response,
    runtime: SupportedRuntime,
    tx: &UnboundedSender<Action>,
) -> Result<(), Error> {
    match response {
        Response::Era(data) => {
            tx.send(Action::Chain(ChainAction::UpdateEra(runtime, data.value)))
                .boxed()?;
        }
        Response::Epoch(data) => {
            tx.send(Action::Chain(ChainAction::UpdateEpoch(runtime, data.value)))
                .boxed()?;
        }
        Response::TotalStaked(data) => {
            tx.send(Action::Chain(ChainAction::UpdateTotalStaked(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::ActiveValidators(data) => {
            tx.send(Action::Chain(ChainAction::UpdateActiveValidators(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::ActiveNominators(data) => {
            tx.send(Action::Chain(ChainAction::UpdateActiveNominators(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::TotalValidators(data) => {
            tx.send(Action::Chain(ChainAction::UpdateTotalValidators(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::TotalNominators(data) => {
            tx.send(Action::Chain(ChainAction::UpdateTotalNominators(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::NominationsQuota(data) => {
            tx.send(Action::Chain(ChainAction::UpdateNominationsQuota(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::AuthorityStatus(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::UpdateStatus(
                account_key,
                data.value.status,
            )))
            .boxed()?;
        }
        Response::AuthorityEraPoints(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::UpdateEraPoints(
                account_key,
                data.value.points,
            )))
            .boxed()?;
        }
        Response::AuthorityPoints(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::UpdatePoints(
                account_key,
                data.value.points,
            )))
            .boxed()?;
        }
        Response::StakeOverview(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            if let Some(overview) = data.value.overview {
                tx.send(Action::Validator(ValidatorAction::UpdateStakeOverview(
                    account_key,
                    overview,
                )))
                .boxed()?;
            } else {
                warn!("No stake overview data found for {}", account_key,);
            }
        }
        Response::StakeLedger(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            if let Some(ledger) = data.value.ledger {
                tx.send(Action::Validator(ValidatorAction::UpdateStakeLedger(
                    account_key,
                    ledger,
                )))
                .boxed()?;
            } else {
                warn!("No stake ledger data found for {}", account_key,);
            }
        }
        Response::ValidatorPrefs(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            if let Some(prefs) = data.value.prefs {
                tx.send(Action::Validator(ValidatorAction::UpdateValidatorPrefs(
                    account_key,
                    prefs,
                )))
                .boxed()?;
            } else {
                warn!("No validator prefs data found for {}", account_key,);
            }
        }
        Response::ValidatorPrefsNext(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            if let Some(prefs) = data.value.prefs {
                tx.send(Action::Validator(
                    ValidatorAction::UpdateValidatorPrefsNext(account_key, prefs),
                ))
                .boxed()?;
            } else {
                warn!("No validator prefs data found for {}", account_key,);
            }
        }
        Response::ValidatorPayee(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::UpdatePayee(
                account_key,
                data.value.payee.clone(),
            )))
            .boxed()?;
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Nominator(NominatorAction::UpdatePayee(
                nominator_key,
                data.value.payee,
            )))
            .boxed()?;
        }
        Response::Nominations(data) => {
            // NOTE: The nominators are listed under the asset hub, as the collators are under
            // their own chain, not under the relay chain as the validators.
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Nominator(NominatorAction::UpdateNominations(
                nominator_key,
                data.value.nominations,
            )))
            .boxed()?;
        }
        Response::NominatorStakeLedger(data) => {
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            if let Some(ledger) = data.value.ledger {
                tx.send(Action::Nominator(NominatorAction::UpdateStakeLedger(
                    nominator_key,
                    ledger,
                )))
                .boxed()?;
            } else {
                warn!("No stake ledger data found for {}", nominator_key,);
            }
        }
        Response::NominatorPayee(data) => {
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Nominator(NominatorAction::UpdatePayee(
                nominator_key,
                data.value.payee,
            )))
            .boxed()?;
        }
        Response::NominatorSupportedProxy(data) => {
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            let proxy_key = ProxyKey::new(runtime, data.value.proxy_type)
                .with_proxy_account(data.value.proxy_account);
            tx.send(Action::Nominator(NominatorAction::AddProxy(
                nominator_key,
                proxy_key,
            )))
            .boxed()?;
        }
        Response::ValidatorNextKeys(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::UpdateNextKeys(
                account_key,
                data.value.keys,
            )))
            .boxed()?;
        }
        Response::ValidatorQueuedKeys(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::UpdateQueuedKeys(
                account_key,
                data.value.keys,
            )))
            .boxed()?;
        }
        Response::Identity(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            if let Some(identity) = data.value.identity {
                tx.send(Action::Validator(ValidatorAction::UpdateIdentity(
                    account_key,
                    identity,
                )))
                .boxed()?;
            } else {
                debug!("No identity data found for {}", account_key,);
            }
        }
        Response::TxSubmitted(data) => {
            spawn_process_transaction_progress(runtime, data.value, tx);
        }
        Response::TxValidated => {
            let _ = tx.send(Action::Transaction(TxAction::Message(
                "transaction validated",
            )));
        }
        Response::TxBroadcasted => {
            let _ = tx.send(Action::Transaction(TxAction::Message(
                "transaction broadcasted",
            )));
        }
        Response::TxNoLongerInBestBlock => {
            let _ = tx.send(Action::Transaction(TxAction::Message(
                "transaction no longer in best block",
            )));
        }
        Response::TxInBestBlock(block_hash) => {
            let _ = tx.send(Action::Transaction(TxAction::InBestBlock(block_hash)));
        }
        Response::TxInFinalizedBlock(block_hash) => {
            let _ = tx.send(Action::Transaction(TxAction::InFinalizedBlock(block_hash)));
        }
        Response::TxSuccess => {
            let _ = tx.send(Action::Transaction(TxAction::Success));
        }
        Response::TxError(err) => {
            let _ = tx.send(Action::Transaction(TxAction::Error(err)));
        }
        Response::EventBonded(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::AddAmountToStakeLedger(
                account_key,
                data.value.amount,
            )))
            .boxed()?;
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Nominator(NominatorAction::AddAmountToStakeLedger(
                nominator_key,
                data.value.amount,
            )))
            .boxed()?;
        }
        Response::EventUnbonded(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::SubChunkFromStakeLedger(
                account_key,
                data.value.chunk.clone(),
            )))
            .boxed()?;
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Nominator(NominatorAction::SubChunkFromStakeLedger(
                nominator_key,
                data.value.chunk,
            )))
            .boxed()?;
        }
        Response::EventWithdrawn(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::AddAmountToBalance(
                account_key,
                data.value.amount,
            )))
            .boxed()?;
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Nominator(NominatorAction::AddAmountToBalance(
                nominator_key,
                data.value.amount,
            )))
            .boxed()?;
        }
        Response::SupportedProxy(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            let proxy_key = ProxyKey::new(runtime, data.value.proxy_type)
                .with_proxy_account(data.value.proxy_account);
            tx.send(Action::Validator(ValidatorAction::AddProxy(
                account_key,
                proxy_key,
            )))
            .boxed()?;
        }
        Response::CollatorSupportedProxy(data) => {
            let collator_key = AccountKey::from_bytes(runtime, data.value.account);
            let proxy_key = ProxyKey::new(runtime, data.value.proxy_type)
                .with_proxy_account(data.value.proxy_account);
            tx.send(Action::Collator(CollatorAction::AddProxy(
                collator_key,
                proxy_key,
            )))
            .boxed()?;
        }
        Response::Balance(data) => {
            let rc_runtime = runtime.relay_chain();
            let account_key = AccountKey::from_bytes(rc_runtime, data.value.account);
            tx.send(Action::Validator(ValidatorAction::UpdateBalance(
                account_key,
                data.value.balance,
            )))
            .boxed()?;
        }
        Response::NominatorBalance(data) => {
            let nominator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Nominator(NominatorAction::UpdateBalance(
                nominator_key,
                data.value.balance,
            )))
            .boxed()?;
        }
        Response::CollatorBalance(data) => {
            let collator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Collator(CollatorAction::UpdateBalance(
                collator_key,
                data.value.balance,
            )))
            .boxed()?;
        }
        Response::AuraAuthorities(_data) => {
            // Raw Aura session public keys, not stashes - not yet consumed by app state.
            // See Response::SessionValidators for the stash-addressable authority set.
        }
        Response::SessionValidators(data) => {
            tx.send(Action::Collator(CollatorAction::UpdateAuraAuthorities(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::AllValidators(data) => {
            tx.send(Action::Validator(ValidatorAction::UpdateAllValidators(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::Invulnerables(data) => {
            tx.send(Action::Collator(CollatorAction::UpdateInvulnerables(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::Candidates(data) => {
            tx.send(Action::Collator(CollatorAction::UpdateCandidates(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::LastAuthoredBlock(data) => {
            let collator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Collator(CollatorAction::UpdateLastAuthoredBlock(
                collator_key,
                data.value.block,
            )))
            .boxed()?;
        }
        Response::CollatorIdentity(data) => {
            if let Some(identity) = data.value.identity {
                tx.send(Action::Collator(CollatorAction::UpdateIdentity(
                    data.value.account,
                    identity,
                )))
                .boxed()?;
            } else {
                debug!(
                    "No identity data found for collator {:?}",
                    data.value.account
                );
            }
        }
        Response::NominatorIdentity(data) => {
            let account_key = AccountKey::from_bytes(
                runtime
                    .relay_chain()
                    .asset_hub_runtime()
                    .expect("every relay has an AssetHub chain"),
                data.value.account,
            );
            if let Some(identity) = data.value.identity {
                tx.send(Action::Nominator(NominatorAction::UpdateIdentity(
                    account_key,
                    identity,
                )))
                .boxed()?;
            } else {
                debug!("No identity data found for nominator {}", account_key);
            }
        }
        Response::CollatorNextKeys(data) => {
            let collator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Collator(CollatorAction::UpdateNextKeys(
                collator_key,
                data.value.keys,
            )))
            .boxed()?;
        }
        Response::CollatorQueuedKeys(data) => {
            let collator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Collator(CollatorAction::UpdateQueuedKeys(
                collator_key,
                data.value.keys,
            )))
            .boxed()?;
        }
        Response::CollatorStatus(data) => {
            let collator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Collator(CollatorAction::UpdateStatus(
                collator_key,
                data.value.status,
            )))
            .boxed()?;
        }
        Response::CollatorDeposit(data) => {
            let collator_key = AccountKey::from_bytes(runtime, data.value.account);
            tx.send(Action::Collator(CollatorAction::UpdateDeposit(
                collator_key,
                data.value.deposit,
            )))
            .boxed()?;
        }
        Response::SessionIndex(data) => {
            tx.send(Action::Chain(ChainAction::UpdateSessionIndex(
                runtime, data.value,
            )))
            .boxed()?;
        }
        Response::SlotDuration(data) => {
            tx.send(Action::Chain(ChainAction::UpdateSlotDuration(
                runtime, data.value,
            )))
            .boxed()?;
        } // _ => {
          //     error!("Unhandled response type: {:?}", response);
          // }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use subxt::utils::AccountId32;
    use suno_primitives::{staking::Nominations, Nominator};
    use tokio::sync::mpsc;

    #[test]
    fn the_nominations_are_dispatched_with_the_key_of_the_nominator_listed() {
        let runtime = SupportedRuntime::AssetHubKusama;
        let stash = AccountId32::from([7; 32]);
        // The nominators are listed under the asset hub of the config
        let nominator = Nominator::new(runtime, stash);
        let nominations = Nominations {
            targets: vec![[1; 32], [2; 32]],
            submitted_in: 42,
            suppressed: false,
        };

        let (tx, mut rx) = mpsc::unbounded_channel();
        let response = Response::nominations([7; 32], Some(nominations.clone()));
        dispatch_response_action(response, runtime, &tx).unwrap();

        match rx.try_recv().unwrap() {
            Action::Nominator(NominatorAction::UpdateNominations(key, data)) => {
                assert_eq!(&key, nominator.key());
                assert_eq!(data, Some(nominations));
            }
            action => panic!("unexpected action {action:?}"),
        }
    }
}
