use crate::node_runtime::runtime_types::bulletin_polkadot_runtime::ProxyType;
use suno_primitives::proxy::SupportedProxy;

/// Helper function to map SupportedProxy to ProxyType
pub fn map_supported_proxy(proxy: SupportedProxy) -> Option<ProxyType> {
    match proxy {
        SupportedProxy::None | SupportedProxy::NonTransfer | SupportedProxy::Collator => None,
        SupportedProxy::Staking => Some(ProxyType::Staking),
        SupportedProxy::StakingOperator => Some(ProxyType::StakingOperator),
    }
}
