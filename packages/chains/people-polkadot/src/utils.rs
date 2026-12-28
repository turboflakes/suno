use crate::node_runtime::runtime_types::people_polkadot_runtime::ProxyType;
use suno_primitives::proxy::SupportedProxy;

/// Helper function to map SupportedProxy to ProxyType
pub fn map_supported_proxy(proxy: SupportedProxy) -> Option<ProxyType> {
    match proxy {
        SupportedProxy::None => None,
        SupportedProxy::Staking => Some(ProxyType::Staking),
        SupportedProxy::StakingOperator => Some(ProxyType::StakingOperator),
        SupportedProxy::NonTransfer => Some(ProxyType::NonTransfer),
        SupportedProxy::Collator => Some(ProxyType::Collator),
    }
}
