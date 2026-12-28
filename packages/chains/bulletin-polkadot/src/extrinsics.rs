use crate::node_runtime;
use crate::node_runtime::runtime_types::{
    bulletin_polkadot_runtime::{RuntimeCall, SessionKeys},
    pallet_session::pallet::Call as SessionCall,
    sp_authority_discovery::app::Public as AuthorityDiscoveryPublic,
    sp_consensus_aura::sr25519::app_sr25519::Public as AuraPublic,
};
use crate::utils::map_supported_proxy;
use subxt::{
    client::{ClientAtBlock, OnlineClientAtBlockImpl},
    utils::AccountId32,
};
use suno_config::CustomConfig;
use suno_error::{Error, ResultExt};
use suno_primitives::{
    proxy::SupportedProxy,
    session::{CollatorSessionKeys, Proof},
    tx::Bytes,
};

pub fn wrap_call_into_proxy(
    api: &ClientAtBlock<CustomConfig, OnlineClientAtBlockImpl<CustomConfig>>,
    call: RuntimeCall,
    proxied_account: &AccountId32,
    supported_proxy: SupportedProxy,
) -> Result<Bytes, Error> {
    let proxy_type = map_supported_proxy(supported_proxy);
    let proxy_call = node_runtime::tx()
        .proxy()
        .proxy((*proxied_account).into(), proxy_type, call);

    let payload = api.tx().call_data(&proxy_call).boxed()?;

    Ok(payload)
}

pub fn session_set_keys(keys: CollatorSessionKeys, proof: Proof) -> Result<RuntimeCall, Error> {
    let (aura, authority_discovery) = keys.aura_and_authority_discovery().boxed()?;

    Ok(RuntimeCall::Session(SessionCall::set_keys {
        keys: SessionKeys {
            aura: AuraPublic(aura),
            authority_discovery: AuthorityDiscoveryPublic(authority_discovery),
        },
        proof: proof.into_bytes(),
    }))
}

pub fn session_purge_keys() -> RuntimeCall {
    RuntimeCall::Session(SessionCall::purge_keys)
}
