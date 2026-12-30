use async_trait::async_trait;
use subxt::{
    client::{ClientAtBlock, OnlineClientAtBlockImpl},
    utils::AccountId32,
    OnlineClientAtBlock,
};
use suno_config::{CustomConfig, Runtime};
use suno_error::Error;
use suno_primitives::{proxy::ProxyKey, AccountKey, Response};

#[async_trait]
pub trait RuntimeFetcher {
    async fn fetch_era_data(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_epoch_data(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_total_staked(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
    ) -> Result<Response, Error>;

    async fn fetch_active_validators_count(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
    ) -> Result<Response, Error>;

    async fn fetch_active_nominators_count(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
    ) -> Result<Response, Error>;

    async fn fetch_total_validators_count(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_total_nominators_count(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_nominations_quota(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_validators_era_points(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
        validator_keys: &[AccountKey],
    ) -> Result<Vec<Response>, Error>;

    async fn fetch_validator_points(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_validators_authority_status(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        validator_keys: &[AccountKey],
    ) -> Result<Vec<Response>, Error>;

    async fn fetch_all_validators(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_validators_queued_keys(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        validator_keys: &[AccountKey],
    ) -> Result<Vec<Response>, Error>;

    async fn fetch_validator_next_keys(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_stake_overview(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_stake_ledger(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_validator_prefs(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_validator_prefs_next(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_validator_payee(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_nominations(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_validator_identity(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_collator_identity(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_nominator_identity(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_proxy_account(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
        proxy: &AccountId32,
    ) -> Result<Vec<Response>, Error>;

    async fn fetch_nominator_stake_ledger(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_nominator_payee(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_and_validate_nominators_proxy_account(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
        proxy: &AccountId32,
    ) -> Result<Vec<Response>, Error>;

    async fn fetch_and_validate_validators_proxy_account(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
        proxy: &AccountId32,
    ) -> Result<Vec<Response>, Error>;

    async fn fetch_and_validate_collators_proxy_account(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
        proxy: &AccountId32,
    ) -> Result<Vec<Response>, Error>;

    async fn fetch_account_balance(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_validators_account_balance(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_collators_account_balance(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_nominators_account_balance(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_aura_authorities(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_session_validators(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_invulnerables(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_candidate_list(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_collator_last_authored_block(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_collators_queued_keys(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        collator_keys: &[AccountKey],
    ) -> Result<Vec<Response>, Error>;

    async fn fetch_collator_next_keys(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error>;

    async fn fetch_slot_duration(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_session_index(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error>;

    async fn fetch_metadata(
        &self,
        api: &ClientAtBlock<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    ) -> Result<Vec<u8>, Error>;
}

#[async_trait]
impl RuntimeFetcher for Runtime {
    async fn fetch_era_data(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match &self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_era_data(api).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_era_data(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_era_data(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_era_data(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_epoch_data(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::Polkadot => suno_polkadot::fetch_epoch_data(api).await,
            Runtime::Kusama => suno_kusama::fetch_epoch_data(api).await,
            Runtime::Paseo => suno_paseo::fetch_epoch_data(api).await,
            Runtime::Westend => suno_westend::fetch_epoch_data(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_total_staked(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_total_staked(api, era_index).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_total_staked(api, era_index).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_total_staked(api, era_index).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_total_staked(api, era_index).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_active_validators_count(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_active_validators_count(api, era_index).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_active_validators_count(api, era_index).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_active_validators_count(api, era_index).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_active_validators_count(api, era_index).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_active_nominators_count(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_active_nominators_count(api, era_index).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_active_nominators_count(api, era_index).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_active_nominators_count(api, era_index).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_active_nominators_count(api, era_index).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_total_validators_count(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_total_validators_count(api).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_total_validators_count(api).await
            }
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_total_validators_count(api).await,
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_total_validators_count(api).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_nominations_quota(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_nominations_quota(api).await
            }
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_nominations_quota(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_nominations_quota(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_nominations_quota(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_total_nominators_count(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_total_nominators_count(api).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_total_nominators_count(api).await
            }
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_total_nominators_count(api).await,
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_total_nominators_count(api).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validators_era_points(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
        validator_keys: &[AccountKey],
    ) -> Result<Vec<Response>, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_validators_era_points(api, era_index, validator_keys)
                    .await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_validators_era_points(api, era_index, validator_keys)
                    .await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_validators_era_points(api, era_index, validator_keys)
                    .await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_validators_era_points(api, era_index, validator_keys)
                    .await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validator_points(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::Polkadot => suno_polkadot::fetch_validator_points(api, stash).await,
            Runtime::Kusama => suno_kusama::fetch_validator_points(api, stash).await,
            Runtime::Paseo => suno_paseo::fetch_validator_points(api, stash).await,
            Runtime::Westend => suno_westend::fetch_validator_points(api, stash).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validators_authority_status(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        validator_keys: &[AccountKey],
    ) -> Result<Vec<Response>, Error> {
        match self {
            Runtime::Polkadot => {
                suno_polkadot::fetch_validators_authority_status(api, validator_keys).await
            }
            Runtime::Kusama => {
                suno_kusama::fetch_validators_authority_status(api, validator_keys).await
            }
            Runtime::Paseo => {
                suno_paseo::fetch_validators_authority_status(api, validator_keys).await
            }
            Runtime::Westend => {
                suno_westend::fetch_validators_authority_status(api, validator_keys).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_all_validators(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_all_validators(api).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_all_validators(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_all_validators(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_all_validators(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validators_queued_keys(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        validator_keys: &[AccountKey],
    ) -> Result<Vec<Response>, Error> {
        match self {
            Runtime::Polkadot => {
                suno_polkadot::fetch_validators_queued_keys(api, validator_keys).await
            }
            Runtime::Kusama => suno_kusama::fetch_validators_queued_keys(api, validator_keys).await,
            Runtime::Paseo => suno_paseo::fetch_validators_queued_keys(api, validator_keys).await,
            Runtime::Westend => {
                suno_westend::fetch_validators_queued_keys(api, validator_keys).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validator_next_keys(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::Polkadot => suno_polkadot::fetch_validator_next_keys(api, stash).await,
            Runtime::Kusama => suno_kusama::fetch_validator_next_keys(api, stash).await,
            Runtime::Paseo => suno_paseo::fetch_validator_next_keys(api, stash).await,
            Runtime::Westend => suno_westend::fetch_validator_next_keys(api, stash).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_stake_overview(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_validator_stake_overview(api, era_index, stash).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_validator_stake_overview(api, era_index, stash).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_validator_stake_overview(api, era_index, stash).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_validator_stake_overview(api, era_index, stash).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_stake_ledger(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_validator_staking_ledger(api, stash).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_validator_staking_ledger(api, stash).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_validator_staking_ledger(api, stash).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_validator_staking_ledger(api, stash).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validator_prefs(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        era_index: u32,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_validator_prefs(api, era_index, stash).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_validator_prefs(api, era_index, stash).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_validator_prefs(api, era_index, stash).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_validator_prefs(api, era_index, stash).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validator_prefs_next(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_validator_prefs_next(api, stash).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_validator_prefs_next(api, stash).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_validator_prefs_next(api, stash).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_validator_prefs_next(api, stash).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validator_payee(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_validator_payee(api, stash).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_validator_payee(api, stash).await
            }
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_validator_payee(api, stash).await,
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_validator_payee(api, stash).await
            }
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_nominations(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_nominations(api, stash).await,
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_nominations(api, stash).await
            }
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_nominations(api, stash).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_nominations(api, stash).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validator_identity(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_identity(api, stash).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_identity(api, stash).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_identity(api, stash).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_identity(api, stash).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_collator_identity(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        // Identity storage is keyed by stash regardless of whether the account is a
        // validator or a collator, so reuse the same per-chain fetch and just relabel
        // the response so dispatch routes it into collator state instead of validator state.
        let response = match self {
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_identity(api, stash).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_identity(api, stash).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_identity(api, stash).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_identity(api, stash).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }?;

        match response {
            Response::Identity(data) => Ok(Response::collator_identity(
                data.value.account,
                data.value.identity,
            )),
            other => Ok(other),
        }
    }

    async fn fetch_nominator_identity(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        // The identity is keyed by stash, so reuse the per-chain fetch and relabel the response
        // so dispatch routes it into the nominators state.
        let response = match self {
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_identity(api, stash).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_identity(api, stash).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_identity(api, stash).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_identity(api, stash).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }?;

        match response {
            Response::Identity(data) => Ok(Response::nominator_identity(
                data.value.account,
                data.value.identity,
            )),
            other => Ok(other),
        }
    }

    async fn fetch_proxy_account(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
        proxy: &AccountId32,
    ) -> Result<Vec<Response>, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::PeopleKusama => {
                suno_people_kusama::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::PeoplePolkadot => {
                suno_people_polkadot::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::PeoplePaseo => {
                suno_people_paseo::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::PeopleWestend => {
                suno_people_westend::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::CoretimeKusama => {
                suno_coretime_kusama::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::CoretimeWestend => {
                suno_coretime_westend::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::CoretimePolkadot => {
                suno_coretime_polkadot::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::BridgeHubKusama => {
                suno_bridge_hub_kusama::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::BridgeHubPolkadot => {
                suno_bridge_hub_polkadot::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::CollectivesWestend => {
                suno_collectives_westend::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            Runtime::BulletinPolkadot => {
                suno_bulletin_polkadot::fetch_and_validate_proxy_account(api, stash, proxy).await
            }
            // NOTE: Bulletin Paseo has no Proxy pallet available on-chain
            // if that changes in the future apply the same changes here
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_and_validate_validators_proxy_account(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
        proxy: &AccountId32,
    ) -> Result<Vec<Response>, Error> {
        let responses = self.fetch_proxy_account(api, stash, proxy).await?;

        let runtime = *self;
        Ok(responses
            .into_iter()
            .filter(|response| match response {
                Response::SupportedProxy(data) => {
                    let proxy_key = ProxyKey::new(runtime, data.value.proxy_type);
                    proxy_key.is_staking_valid()
                        || proxy_key.is_staking_operator_valid()
                        || proxy_key.is_non_transfer_valid()
                        || !proxy_key.is_valid()
                }
                _ => true,
            })
            .map(|response| response.with_proxy_account(*proxy.as_ref()))
            .collect())
    }

    async fn fetch_nominator_stake_ledger(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        // The ledger is read the same way for every stash, it's the response that tells whom
        // it belongs to
        Ok(match self.fetch_stake_ledger(api, stash).await? {
            Response::StakeLedger(data) => Response::NominatorStakeLedger(data),
            other => other,
        })
    }

    async fn fetch_nominator_payee(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        Ok(match self.fetch_validator_payee(api, stash).await? {
            Response::ValidatorPayee(data) => Response::NominatorPayee(data),
            other => other,
        })
    }

    async fn fetch_and_validate_nominators_proxy_account(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
        proxy: &AccountId32,
    ) -> Result<Vec<Response>, Error> {
        let responses = self.fetch_proxy_account(api, stash, proxy).await?;

        let runtime = *self;
        Ok(responses
            .into_iter()
            .filter_map(|response| match response {
                Response::SupportedProxy(data) => {
                    let proxy_key = ProxyKey::new(runtime, data.value.proxy_type);
                    (proxy_key.is_staking_valid()
                        || proxy_key.is_staking_operator_valid()
                        || proxy_key.is_non_transfer_valid()
                        || !proxy_key.is_valid())
                    .then(|| Response::NominatorSupportedProxy(data))
                }
                other => Some(other),
            })
            .map(|response| response.with_proxy_account(*proxy.as_ref()))
            .collect())
    }

    async fn fetch_and_validate_collators_proxy_account(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
        proxy: &AccountId32,
    ) -> Result<Vec<Response>, Error> {
        let responses = self.fetch_proxy_account(api, stash, proxy).await?;

        let runtime = *self;
        Ok(responses
            .into_iter()
            .filter_map(|response| match response {
                Response::SupportedProxy(data) => {
                    let proxy_key = ProxyKey::new(runtime, data.value.proxy_type);
                    (proxy_key.is_collator_valid()
                        || proxy_key.is_non_transfer_valid()
                        || proxy_key.is_session_keys_valid()
                        || !proxy_key.is_valid())
                    .then(|| Response::CollatorSupportedProxy(data))
                }
                other => Some(other),
            })
            .map(|response| response.with_proxy_account(*proxy.as_ref()))
            .collect())
    }

    async fn fetch_account_balance(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_balance(api, stash).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_balance(api, stash).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_balance(api, stash).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_balance(api, stash).await,
            Runtime::CoretimeKusama => suno_coretime_kusama::fetch_balance(api, stash).await,
            Runtime::CoretimeWestend => suno_coretime_westend::fetch_balance(api, stash).await,
            Runtime::CoretimePolkadot => suno_coretime_polkadot::fetch_balance(api, stash).await,
            Runtime::BridgeHubKusama => suno_bridge_hub_kusama::fetch_balance(api, stash).await,
            Runtime::BridgeHubPolkadot => suno_bridge_hub_polkadot::fetch_balance(api, stash).await,
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_balance(api, stash).await
            }
            Runtime::CollectivesWestend => {
                suno_collectives_westend::fetch_balance(api, stash).await
            }
            Runtime::PeopleKusama => suno_people_kusama::fetch_balance(api, stash).await,
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_balance(api, stash).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_balance(api, stash).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_balance(api, stash).await,
            Runtime::BulletinPaseo => suno_bulletin_paseo::fetch_balance(api, stash).await,
            Runtime::BulletinPolkadot => suno_bulletin_polkadot::fetch_balance(api, stash).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_validators_account_balance(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        let response = self.fetch_account_balance(api, stash).await?;

        Ok(response)
    }

    async fn fetch_collators_account_balance(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        let response = self.fetch_account_balance(api, stash).await?;

        Ok(match response {
            Response::Balance(data) => Response::CollatorBalance(data),
            other => other,
        })
    }

    async fn fetch_nominators_account_balance(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        let response = self.fetch_account_balance(api, stash).await?;

        Ok(match response {
            Response::Balance(data) => Response::NominatorBalance(data),
            other => other,
        })
    }

    async fn fetch_aura_authorities(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_aura_authorities(api).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_aura_authorities(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_aura_authorities(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_aura_authorities(api).await,
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_aura_authorities(api).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_aura_authorities(api).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_aura_authorities(api).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_aura_authorities(api).await,
            Runtime::BridgeHubPolkadot => {
                suno_bridge_hub_polkadot::fetch_aura_authorities(api).await
            }
            Runtime::BridgeHubKusama => suno_bridge_hub_kusama::fetch_aura_authorities(api).await,
            Runtime::CoretimePolkadot => suno_coretime_polkadot::fetch_aura_authorities(api).await,
            Runtime::CoretimeKusama => suno_coretime_kusama::fetch_aura_authorities(api).await,
            Runtime::CoretimeWestend => suno_coretime_westend::fetch_aura_authorities(api).await,
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_aura_authorities(api).await
            }
            Runtime::CollectivesWestend => {
                suno_collectives_westend::fetch_aura_authorities(api).await
            }
            Runtime::BulletinPolkadot => suno_bulletin_polkadot::fetch_aura_authorities(api).await,
            Runtime::BulletinPaseo => suno_bulletin_paseo::fetch_aura_authorities(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_session_validators(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_session_validators(api).await
            }
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_session_validators(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_session_validators(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_session_validators(api).await,
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_session_validators(api).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_session_validators(api).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_session_validators(api).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_session_validators(api).await,
            Runtime::BridgeHubPolkadot => {
                suno_bridge_hub_polkadot::fetch_session_validators(api).await
            }
            Runtime::BridgeHubKusama => suno_bridge_hub_kusama::fetch_session_validators(api).await,
            Runtime::CoretimePolkadot => {
                suno_coretime_polkadot::fetch_session_validators(api).await
            }
            Runtime::CoretimeKusama => suno_coretime_kusama::fetch_session_validators(api).await,
            Runtime::CoretimeWestend => suno_coretime_westend::fetch_session_validators(api).await,
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_session_validators(api).await
            }
            Runtime::CollectivesWestend => {
                suno_collectives_westend::fetch_session_validators(api).await
            }
            Runtime::BulletinPolkadot => {
                suno_bulletin_polkadot::fetch_session_validators(api).await
            }
            Runtime::BulletinPaseo => suno_bulletin_paseo::fetch_session_validators(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_invulnerables(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_invulnerables(api).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_invulnerables(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_invulnerables(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_invulnerables(api).await,
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_invulnerables(api).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_invulnerables(api).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_invulnerables(api).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_invulnerables(api).await,
            Runtime::BridgeHubPolkadot => suno_bridge_hub_polkadot::fetch_invulnerables(api).await,
            Runtime::BridgeHubKusama => suno_bridge_hub_kusama::fetch_invulnerables(api).await,
            Runtime::CoretimePolkadot => suno_coretime_polkadot::fetch_invulnerables(api).await,
            Runtime::CoretimeKusama => suno_coretime_kusama::fetch_invulnerables(api).await,
            Runtime::CoretimeWestend => suno_coretime_westend::fetch_invulnerables(api).await,
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_invulnerables(api).await
            }
            Runtime::CollectivesWestend => suno_collectives_westend::fetch_invulnerables(api).await,
            Runtime::BulletinPolkadot => suno_bulletin_polkadot::fetch_invulnerables(api).await,
            Runtime::BulletinPaseo => suno_bulletin_paseo::fetch_invulnerables(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_candidate_list(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_candidate_list(api).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_candidate_list(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_candidate_list(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_candidate_list(api).await,
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_candidate_list(api).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_candidate_list(api).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_candidate_list(api).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_candidate_list(api).await,
            Runtime::BridgeHubPolkadot => suno_bridge_hub_polkadot::fetch_candidate_list(api).await,
            Runtime::BridgeHubKusama => suno_bridge_hub_kusama::fetch_candidate_list(api).await,
            Runtime::CoretimePolkadot => suno_coretime_polkadot::fetch_candidate_list(api).await,
            Runtime::CoretimeKusama => suno_coretime_kusama::fetch_candidate_list(api).await,
            Runtime::CoretimeWestend => suno_coretime_westend::fetch_candidate_list(api).await,
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_candidate_list(api).await
            }
            Runtime::CollectivesWestend => {
                suno_collectives_westend::fetch_candidate_list(api).await
            }
            Runtime::BulletinPolkadot => suno_bulletin_polkadot::fetch_candidate_list(api).await,
            Runtime::BulletinPaseo => suno_bulletin_paseo::fetch_candidate_list(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_collator_last_authored_block(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::PeoplePolkadot => {
                suno_people_polkadot::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::PeopleKusama => {
                suno_people_kusama::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::PeoplePaseo => {
                suno_people_paseo::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::PeopleWestend => {
                suno_people_westend::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::BridgeHubPolkadot => {
                suno_bridge_hub_polkadot::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::BridgeHubKusama => {
                suno_bridge_hub_kusama::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::CoretimePolkadot => {
                suno_coretime_polkadot::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::CoretimeKusama => {
                suno_coretime_kusama::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::CoretimeWestend => {
                suno_coretime_westend::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::CollectivesWestend => {
                suno_collectives_westend::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::BulletinPolkadot => {
                suno_bulletin_polkadot::fetch_collator_last_authored_block(api, stash).await
            }
            Runtime::BulletinPaseo => {
                suno_bulletin_paseo::fetch_collator_last_authored_block(api, stash).await
            }

            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_collators_queued_keys(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        collator_keys: &[AccountKey],
    ) -> Result<Vec<Response>, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::PeoplePolkadot => {
                suno_people_polkadot::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::PeopleKusama => {
                suno_people_kusama::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::PeoplePaseo => {
                suno_people_paseo::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::PeopleWestend => {
                suno_people_westend::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::BridgeHubPolkadot => {
                suno_bridge_hub_polkadot::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::BridgeHubKusama => {
                suno_bridge_hub_kusama::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::CoretimePolkadot => {
                suno_coretime_polkadot::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::CoretimeKusama => {
                suno_coretime_kusama::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::CoretimeWestend => {
                suno_coretime_westend::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::CollectivesWestend => {
                suno_collectives_westend::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::BulletinPolkadot => {
                suno_bulletin_polkadot::fetch_collators_queued_keys(api, collator_keys).await
            }
            Runtime::BulletinPaseo => {
                suno_bulletin_paseo::fetch_collators_queued_keys(api, collator_keys).await
            }

            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_collator_next_keys(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
        stash: &AccountId32,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => {
                suno_asset_hub_polkadot::fetch_collator_next_keys(api, stash).await
            }
            Runtime::AssetHubKusama => {
                suno_asset_hub_kusama::fetch_collator_next_keys(api, stash).await
            }
            Runtime::AssetHubPaseo => {
                suno_asset_hub_paseo::fetch_collator_next_keys(api, stash).await
            }
            Runtime::AssetHubWestend => {
                suno_asset_hub_westend::fetch_collator_next_keys(api, stash).await
            }
            Runtime::PeoplePolkadot => {
                suno_people_polkadot::fetch_collator_next_keys(api, stash).await
            }
            Runtime::PeopleKusama => suno_people_kusama::fetch_collator_next_keys(api, stash).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_collator_next_keys(api, stash).await,
            Runtime::PeopleWestend => {
                suno_people_westend::fetch_collator_next_keys(api, stash).await
            }
            Runtime::BridgeHubPolkadot => {
                suno_bridge_hub_polkadot::fetch_collator_next_keys(api, stash).await
            }
            Runtime::BridgeHubKusama => {
                suno_bridge_hub_kusama::fetch_collator_next_keys(api, stash).await
            }
            Runtime::CoretimePolkadot => {
                suno_coretime_polkadot::fetch_collator_next_keys(api, stash).await
            }
            Runtime::CoretimeKusama => {
                suno_coretime_kusama::fetch_collator_next_keys(api, stash).await
            }
            Runtime::CoretimeWestend => {
                suno_coretime_westend::fetch_collator_next_keys(api, stash).await
            }
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_collator_next_keys(api, stash).await
            }
            Runtime::CollectivesWestend => {
                suno_collectives_westend::fetch_collator_next_keys(api, stash).await
            }
            Runtime::BulletinPolkadot => {
                suno_bulletin_polkadot::fetch_collator_next_keys(api, stash).await
            }
            Runtime::BulletinPaseo => {
                suno_bulletin_paseo::fetch_collator_next_keys(api, stash).await
            }

            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_slot_duration(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_slot_duration(api).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_slot_duration(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_slot_duration(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_slot_duration(api).await,
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_slot_duration(api).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_slot_duration(api).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_slot_duration(api).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_slot_duration(api).await,
            Runtime::BridgeHubPolkadot => suno_bridge_hub_polkadot::fetch_slot_duration(api).await,
            Runtime::BridgeHubKusama => suno_bridge_hub_kusama::fetch_slot_duration(api).await,
            Runtime::CoretimePolkadot => suno_coretime_polkadot::fetch_slot_duration(api).await,
            Runtime::CoretimeKusama => suno_coretime_kusama::fetch_slot_duration(api).await,
            Runtime::CoretimeWestend => suno_coretime_westend::fetch_slot_duration(api).await,
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_slot_duration(api).await
            }
            Runtime::CollectivesWestend => suno_collectives_westend::fetch_slot_duration(api).await,
            Runtime::BulletinPolkadot => suno_bulletin_polkadot::fetch_slot_duration(api).await,
            Runtime::BulletinPaseo => suno_bulletin_paseo::fetch_slot_duration(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_session_index(
        &self,
        api: &OnlineClientAtBlock<CustomConfig>,
    ) -> Result<Response, Error> {
        match self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_session_index(api).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_session_index(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_session_index(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_session_index(api).await,
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_session_index(api).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_session_index(api).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_session_index(api).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_session_index(api).await,
            Runtime::BridgeHubPolkadot => suno_bridge_hub_polkadot::fetch_session_index(api).await,
            Runtime::BridgeHubKusama => suno_bridge_hub_kusama::fetch_session_index(api).await,
            Runtime::CoretimePolkadot => suno_coretime_polkadot::fetch_session_index(api).await,
            Runtime::CoretimeKusama => suno_coretime_kusama::fetch_session_index(api).await,
            Runtime::CoretimeWestend => suno_coretime_westend::fetch_session_index(api).await,
            Runtime::CollectivesPolkadot => {
                suno_collectives_polkadot::fetch_session_index(api).await
            }
            Runtime::CollectivesWestend => suno_collectives_westend::fetch_session_index(api).await,
            Runtime::BulletinPolkadot => suno_bulletin_polkadot::fetch_session_index(api).await,
            Runtime::BulletinPaseo => suno_bulletin_paseo::fetch_session_index(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }

    async fn fetch_metadata(
        &self,
        api: &ClientAtBlock<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    ) -> Result<Vec<u8>, Error> {
        match self {
            Runtime::AssetHubPolkadot => suno_asset_hub_polkadot::fetch_metadata(api).await,
            Runtime::AssetHubKusama => suno_asset_hub_kusama::fetch_metadata(api).await,
            Runtime::AssetHubPaseo => suno_asset_hub_paseo::fetch_metadata(api).await,
            Runtime::AssetHubWestend => suno_asset_hub_westend::fetch_metadata(api).await,
            Runtime::Polkadot => suno_polkadot::fetch_metadata(api).await,
            Runtime::Kusama => suno_kusama::fetch_metadata(api).await,
            Runtime::Paseo => suno_paseo::fetch_metadata(api).await,
            Runtime::Westend => suno_westend::fetch_metadata(api).await,
            Runtime::PeoplePolkadot => suno_people_polkadot::fetch_metadata(api).await,
            Runtime::PeopleKusama => suno_people_kusama::fetch_metadata(api).await,
            Runtime::PeoplePaseo => suno_people_paseo::fetch_metadata(api).await,
            Runtime::PeopleWestend => suno_people_westend::fetch_metadata(api).await,
            Runtime::BridgeHubPolkadot => suno_bridge_hub_polkadot::fetch_metadata(api).await,
            Runtime::BridgeHubKusama => suno_bridge_hub_kusama::fetch_metadata(api).await,
            Runtime::CoretimePolkadot => suno_coretime_polkadot::fetch_metadata(api).await,
            Runtime::CoretimeKusama => suno_coretime_kusama::fetch_metadata(api).await,
            Runtime::CoretimeWestend => suno_coretime_westend::fetch_metadata(api).await,
            Runtime::CollectivesPolkadot => suno_collectives_polkadot::fetch_metadata(api).await,
            Runtime::CollectivesWestend => suno_collectives_westend::fetch_metadata(api).await,
            Runtime::BulletinPolkadot => suno_bulletin_polkadot::fetch_metadata(api).await,
            Runtime::BulletinPaseo => suno_bulletin_paseo::fetch_metadata(api).await,
            _ => Err(Error::UnsupportedRuntime(*self)),
        }
    }
}
