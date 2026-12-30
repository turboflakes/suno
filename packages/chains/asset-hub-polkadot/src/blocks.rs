use crate::{
    constants::fetch_bonding_duration,
    node_runtime::{
        proxy::{calls::Proxy, events::ProxyExecuted},
        runtime_types::{
            asset_hub_polkadot_runtime::RuntimeCall,
            pallet_collator_selection::pallet::Call as CollatorSelectionCall,
            pallet_session::pallet::Call as SessionCall,
            pallet_staking_async::pallet::pallet::Call as StakingCall,
            pallet_staking_async_rc_client::pallet::Call as StakingRcClientCall,
        },
        session::events::NewSession,
        staking::events::{Bonded, Chilled, EraPaid, Unbonded, ValidatorPrefsSet, Withdrawn},
    },
    storage::{
        fetch_active_era_info, fetch_balance, fetch_candidacy_bond, fetch_era_data,
        fetch_nominations, map_payee_from_reward_destination,
    },
};
use sp_arithmetic::Perbill;
use subxt::{
    client::OnlineClientAtBlockImpl,
    events::Events,
    extrinsics::{ExtrinsicEvents, Extrinsics},
    utils::MultiAddress,
    OnlineClientAtBlock,
};
use suno_config::CustomConfig;
use suno_error::{Error, ResultExt};
use suno_primitives::{
    collator::CollatorStatus,
    session::{CollatorSessionKeys, Keys},
    staking::{Chunk, ValidatorPrefs},
    Response,
};

pub async fn process_runtime_events(
    api: &OnlineClientAtBlock<CustomConfig>,
    events: Events<CustomConfig>,
) -> Result<Vec<Response>, Error> {
    let mut processed_events: Vec<Response> = Vec::new();
    for event in events.iter() {
        let event = event.boxed()?;

        if event.is::<EraPaid>() {
            let response = fetch_era_data(api).await?;
            processed_events.push(response);
        } else if let Some(ev) = event.decode_fields_as::<Bonded>() {
            let ev = ev.boxed()?;
            let account_bytes = *(ev.stash).as_ref();
            let response = Response::event_bonded(account_bytes, ev.amount);
            processed_events.push(response);
        } else if let Some(ev) = event.decode_fields_as::<Unbonded>() {
            let ev = ev.boxed()?;
            let era_info = fetch_active_era_info(api).await?;
            let duration = fetch_bonding_duration(api).await?;
            let chunk = Chunk::new(era_info.index + duration, ev.amount);
            let account_bytes = *(ev.stash).as_ref();
            let response = Response::event_unbonded(account_bytes, chunk);
            processed_events.push(response);
        } else if let Some(ev) = event.decode_fields_as::<Withdrawn>() {
            let ev = ev.boxed()?;
            let account_bytes = *(ev.stash).as_ref();
            let response = Response::event_withdrawn(account_bytes, ev.amount);
            processed_events.push(response);
        } else if let Some(ev) = event.decode_fields_as::<Chilled>() {
            let ev = ev.boxed()?;
            let account_bytes = *(ev.stash).as_ref();
            let prefs = ValidatorPrefs::new(Perbill::zero(), false);
            let response = Response::validator_prefs_next(account_bytes, Some(prefs));
            processed_events.push(response);
            let response = Response::nominations(account_bytes, None);
            processed_events.push(response);
        } else if let Some(ev) = event.decode_fields_as::<ValidatorPrefsSet>() {
            let ev = ev.boxed()?;
            let account_bytes = *(ev.stash).as_ref();
            let prefs =
                ValidatorPrefs::new(Perbill::from_parts(ev.prefs.commission.0), ev.prefs.blocked);
            let response = Response::validator_prefs_next(account_bytes, Some(prefs));
            processed_events.push(response);
        } else if let Some(ev) = event.decode_fields_as::<NewSession>() {
            let ev = ev.boxed()?;
            let response = Response::session_index(ev.session_index);
            processed_events.push(response);
        }
        // else if let Some(ev) = event.as_event::<PayeeSet>().boxed()? {}
        // TODO: Event PayeeSet is currently not available in the runtime
        // so we process the extrinsic directly
    }
    Ok(processed_events)
}

pub async fn process_block_extrinsics(
    api: &OnlineClientAtBlock<CustomConfig>,
    extrinsics: Extrinsics<'_, CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
) -> Result<Vec<Response>, Error> {
    let mut processed_extrinsics: Vec<Response> = Vec::new();
    for ext in extrinsics.find::<Proxy>() {
        let ext = ext.boxed()?;
        if let MultiAddress::Id(stash) = ext.real {
            let call = ext.call;
            if let RuntimeCall::Staking(StakingCall::nominate { .. }) = call.as_ref() {
                let res = fetch_nominations(api, &stash).await?;
                processed_extrinsics.push(res);
            } else if let RuntimeCall::Staking(StakingCall::set_payee { payee }) = call.as_ref() {
                let payee = map_payee_from_reward_destination(payee.clone());
                let account_bytes = *stash.as_ref();
                let res = Response::validator_payee(account_bytes, payee);
                processed_extrinsics.push(res);
            } else if let RuntimeCall::StakingRcClient(StakingRcClientCall::set_keys {
                keys, ..
            }) = call.as_ref()
            {
                let keys = Keys::from_bytes(keys).boxed()?;
                let account_bytes = *stash.as_ref();
                let res = Response::validator_next_keys(account_bytes, Some(keys));
                processed_extrinsics.push(res);
            } else if let RuntimeCall::StakingRcClient(StakingRcClientCall::purge_keys { .. }) =
                call.as_ref()
            {
                let account_bytes = *stash.as_ref();
                let res = Response::validator_next_keys(account_bytes, None);
                processed_extrinsics.push(res);
            } else if let RuntimeCall::Session(SessionCall::set_keys { keys, .. }) = call.as_ref() {
                let account_bytes = *stash.as_ref();
                let res = Response::collator_next_keys(
                    account_bytes,
                    Some(CollatorSessionKeys::new(
                        keys.aura.0,
                        Some(keys.authority_discovery.0),
                    )),
                );
                processed_extrinsics.push(res);
            } else if let RuntimeCall::Session(SessionCall::purge_keys) = call.as_ref() {
                let account_bytes = *stash.as_ref();
                let res = Response::collator_next_keys(account_bytes, None);
                processed_extrinsics.push(res);
            } else if let RuntimeCall::CollatorSelection(
                CollatorSelectionCall::register_as_candidate,
            ) = call.as_ref()
            {
                let account_bytes = *stash.as_ref();
                let res = Response::collator_status(account_bytes, CollatorStatus::Candidate);
                processed_extrinsics.push(res);
                // Fetch candidacy bond and update collator deposit
                let deposit = fetch_candidacy_bond(api).await?;
                let res = Response::collator_deposit(account_bytes, deposit);
                processed_extrinsics.push(res);
                // Fetch account balance and update collator balance
                let res = fetch_balance(api, &stash).await?;
                processed_extrinsics.push(res);
            } else if let RuntimeCall::CollatorSelection(CollatorSelectionCall::leave_intent) =
                call.as_ref()
            {
                let account_bytes = *stash.as_ref();
                let res = Response::collator_status(account_bytes, CollatorStatus::Exiting);
                processed_extrinsics.push(res);
                // Set collator deposit to 0
                let res = Response::collator_deposit(account_bytes, 0);
                processed_extrinsics.push(res);
                // Fetch account balance and update collator balance
                let res = fetch_balance(api, &stash).await?;
                processed_extrinsics.push(res);
            } else if let RuntimeCall::CollatorSelection(CollatorSelectionCall::update_bond {
                new_deposit,
            }) = call.as_ref()
            {
                let account_bytes = *stash.as_ref();
                let res = Response::collator_deposit(account_bytes, *new_deposit);
                processed_extrinsics.push(res);
                // Fetch account balance and update collator balance
                let res = fetch_balance(api, &stash).await?;
                processed_extrinsics.push(res);
            }
        }
    }
    Ok(processed_extrinsics)
}

pub fn process_transaction_events(
    events: ExtrinsicEvents<CustomConfig>,
) -> Result<Vec<Response>, Error> {
    let mut processed_events: Vec<Response> = Vec::new();
    for event in events.iter() {
        let event = event.boxed()?;

        if let Some(ev) = event.decode_fields_as::<ProxyExecuted>() {
            let ev = ev.boxed()?;
            match ev.result {
                Ok(_) => {
                    processed_events.push(Response::TxSuccess);
                }
                Err(err) => {
                    processed_events.push(Response::TxError(format!(
                        "ProxyExecuted with error {:?}",
                        err
                    )));
                } // TODO: handle DispatchError
                  // Err(err) => match err {
                  //     DispatchError::Module(data) => {
                  //         info!("ProxyExecuted event: {:?}", data.index);
                  //         let metadata = api.metadata();
                  //         if let Some(pallet) = metadata.pallet_by_index(data.index.into()) {
                  //             // Get the error variant based on the first byte of error_data
                  //             if let Some(error_index) = data.error.first() {
                  //                 if let Some(error) = pallet.error_variant_by_index(*error_index) {
                  //                     info!("Error: {:?}", error.docs.join("\n"));
                  //                 }
                  //             } else {
                  //                 return Err("Empty error data".into());
                  //             }
                  //         }
                  //     }
                  //     _ => {}
                  // },
            }
        }
    }
    Ok(processed_events)
}
