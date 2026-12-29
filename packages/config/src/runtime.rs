use crate::config::CONFIG;
use crate::error::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::str::FromStr;
use subxt::utils::{AccountId32, H256};
use tracing::info;

pub const POLKADOT_SPEC: &str = include_str!("../chain-specs/polkadot.json");
pub const ASSET_HUB_POLKADOT_SPEC: &str = include_str!("../chain-specs/asset-hub-polkadot.json");
pub const PEOPLE_POLKADOT_SPEC: &str = include_str!("../chain-specs/people-polkadot.json");
pub const BRIDGE_HUB_POLKADOT_SPEC: &str = include_str!("../chain-specs/bridge-hub-polkadot.json");
pub const CORETIME_POLKADOT_SPEC: &str = include_str!("../chain-specs/coretime-polkadot.json");
pub const COLLECTIVES_POLKADOT_SPEC: &str =
    include_str!("../chain-specs/collectives-polkadot.json");
pub const BULLETIN_POLKADOT_SPEC: &str = include_str!("../chain-specs/bulletin-polkadot.json");

pub const KUSAMA_SPEC: &str = include_str!("../chain-specs/kusama.json");
pub const ASSET_HUB_KUSAMA_SPEC: &str = include_str!("../chain-specs/asset-hub-kusama.json");
pub const PEOPLE_KUSAMA_SPEC: &str = include_str!("../chain-specs/people-kusama.json");
pub const BRIDGE_HUB_KUSAMA_SPEC: &str = include_str!("../chain-specs/bridge-hub-kusama.json");
pub const CORETIME_KUSAMA_SPEC: &str = include_str!("../chain-specs/coretime-kusama.json");

pub const PASEO_SPEC: &str = include_str!("../chain-specs/paseo.json");
pub const ASSET_HUB_PASEO_SPEC: &str = include_str!("../chain-specs/asset-hub-paseo.json");
pub const PEOPLE_PASEO_SPEC: &str = include_str!("../chain-specs/people-paseo.json");
pub const BULLETIN_PASEO_SPEC: &str = include_str!("../chain-specs/bulletin-paseo.json");

pub const WESTEND_SPEC: &str = include_str!("../chain-specs/westend.json");
pub const ASSET_HUB_WESTEND_SPEC: &str = include_str!("../chain-specs/asset-hub-westend.json");
pub const PEOPLE_WESTEND_SPEC: &str = include_str!("../chain-specs/people-westend.json");
pub const CORETIME_WESTEND_SPEC: &str = include_str!("../chain-specs/coretime-westend.json");
pub const COLLECTIVES_WESTEND_SPEC: &str = include_str!("../chain-specs/collectives-westend.json");

pub type Runtime = SupportedRuntime;

/// Supported chains. Each variant represents a supported chain, with a unique identifier.
///
/// The order of variants is important, as it determines the order in which chains are displayed.
///
#[derive(Copy, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Ord, PartialOrd, Debug)]
#[serde(rename_all = "lowercase")]
pub enum SupportedRuntime {
    Polkadot,
    Kusama,
    Paseo,
    Westend,
    #[serde(rename = "asset_hub_polkadot")]
    AssetHubPolkadot,
    #[serde(rename = "people_polkadot")]
    PeoplePolkadot,
    #[serde(rename = "bridge_hub_polkadot")]
    BridgeHubPolkadot,
    #[serde(rename = "coretime_polkadot")]
    CoretimePolkadot,
    #[serde(rename = "collectives_polkadot")]
    CollectivesPolkadot,
    #[serde(rename = "bulletin_polkadot")]
    BulletinPolkadot,
    #[serde(rename = "asset_hub_kusama")]
    AssetHubKusama,
    #[serde(rename = "people_kusama")]
    PeopleKusama,
    #[serde(rename = "bridge_hub_kusama")]
    BridgeHubKusama,
    #[serde(rename = "coretime_kusama")]
    CoretimeKusama,
    #[serde(rename = "asset_hub_paseo")]
    AssetHubPaseo,
    #[serde(rename = "bridge_hub_paseo")]
    BridgeHubPaseo,
    #[serde(rename = "people_paseo")]
    PeoplePaseo,
    #[serde(rename = "bulletin_paseo")]
    BulletinPaseo,
    #[serde(rename = "asset_hub_westend")]
    AssetHubWestend,
    #[serde(rename = "people_westend")]
    PeopleWestend,
    #[serde(rename = "bridge_hub_westend")]
    BridgeHubWestend,
    #[serde(rename = "coretime_westend")]
    CoretimeWestend,
    #[serde(rename = "collectives_westend")]
    CollectivesWestend,
}

impl SupportedRuntime {
    pub fn relay_chain(&self) -> Self {
        match &self {
            Self::Polkadot
            | Self::AssetHubPolkadot
            | Self::BridgeHubPolkadot
            | Self::PeoplePolkadot
            | Self::CoretimePolkadot
            | Self::CollectivesPolkadot
            | Self::BulletinPolkadot => Self::Polkadot,
            Self::Kusama
            | Self::AssetHubKusama
            | Self::BridgeHubKusama
            | Self::PeopleKusama
            | Self::CoretimeKusama => Self::Kusama,
            Self::Paseo
            | Self::AssetHubPaseo
            | Self::BridgeHubPaseo
            | Self::PeoplePaseo
            | Self::BulletinPaseo => Self::Paseo,
            Self::Westend
            | Self::AssetHubWestend
            | Self::BridgeHubWestend
            | Self::PeopleWestend
            | Self::CoretimeWestend
            | Self::CollectivesWestend => Self::Westend,
        }
    }

    pub fn is_asset_hub(&self) -> bool {
        matches!(
            self,
            Self::AssetHubPolkadot
                | Self::AssetHubKusama
                | Self::AssetHubPaseo
                | Self::AssetHubWestend
        )
    }

    pub fn asset_hub_runtime(&self) -> Option<Self> {
        match &self {
            Self::Polkadot => Some(Self::AssetHubPolkadot),
            Self::Kusama => Some(Self::AssetHubKusama),
            Self::Paseo => Some(Self::AssetHubPaseo),
            Self::Westend => Some(Self::AssetHubWestend),
            _ => None,
        }
    }

    pub fn people_runtime(&self) -> Option<Self> {
        match &self {
            Self::Polkadot => Some(Self::PeoplePolkadot),
            Self::Kusama => Some(Self::PeopleKusama),
            Self::Paseo => Some(Self::PeoplePaseo),
            Self::Westend => Some(Self::PeopleWestend),
            _ => None,
        }
    }

    pub fn bridge_hub_runtime(&self) -> Option<Self> {
        match &self {
            Self::Polkadot => Some(Self::BridgeHubPolkadot),
            Self::Kusama => Some(Self::BridgeHubKusama),
            _ => None,
        }
    }

    pub fn collectives_runtime(&self) -> Option<Self> {
        match &self {
            Self::Polkadot => Some(Self::CollectivesPolkadot),
            Self::Westend => Some(Self::CollectivesWestend),
            _ => None,
        }
    }

    pub fn coretime_runtime(&self) -> Option<Self> {
        match &self {
            Self::Polkadot => Some(Self::CoretimePolkadot),
            Self::Kusama => Some(Self::CoretimeKusama),
            Self::Westend => Some(Self::CoretimeWestend),
            _ => None,
        }
    }

    pub fn bulletin_runtime(&self) -> Option<Self> {
        match &self {
            Self::Polkadot => Some(Self::BulletinPolkadot),
            Self::Paseo => Some(Self::BulletinPaseo),
            _ => None,
        }
    }

    pub fn default_system_chains(&self) -> Vec<Self> {
        match &self {
            Self::Polkadot => vec![
                Self::AssetHubPolkadot,
                Self::PeoplePolkadot,
                Self::CoretimePolkadot,
                Self::BridgeHubPolkadot,
                Self::CollectivesPolkadot,
                Self::BulletinPolkadot,
            ],
            Self::Kusama => vec![
                Self::AssetHubKusama,
                Self::PeopleKusama,
                Self::CoretimeKusama,
                Self::BridgeHubKusama,
            ],
            Self::Paseo => vec![Self::AssetHubPaseo, Self::PeoplePaseo, Self::BulletinPaseo],
            Self::Westend => vec![
                Self::AssetHubWestend,
                Self::PeopleWestend,
                Self::CoretimeWestend,
                Self::CollectivesWestend,
            ],
            _ => panic!("Unsupported relay-chain"),
        }
    }

    pub fn chain_specs(&self) -> &str {
        match &self {
            Self::Polkadot => POLKADOT_SPEC,
            Self::Kusama => KUSAMA_SPEC,
            Self::Westend => WESTEND_SPEC,
            Self::Paseo => PASEO_SPEC,
            Self::PeoplePolkadot => PEOPLE_POLKADOT_SPEC,
            Self::PeopleKusama => PEOPLE_KUSAMA_SPEC,
            Self::PeopleWestend => PEOPLE_WESTEND_SPEC,
            Self::PeoplePaseo => PEOPLE_PASEO_SPEC,
            Self::AssetHubPolkadot => ASSET_HUB_POLKADOT_SPEC,
            Self::AssetHubKusama => ASSET_HUB_KUSAMA_SPEC,
            Self::AssetHubWestend => ASSET_HUB_WESTEND_SPEC,
            Self::AssetHubPaseo => ASSET_HUB_PASEO_SPEC,
            Self::BridgeHubPolkadot => BRIDGE_HUB_POLKADOT_SPEC,
            Self::BridgeHubKusama => BRIDGE_HUB_KUSAMA_SPEC,
            Self::CoretimePolkadot => CORETIME_POLKADOT_SPEC,
            Self::CoretimeKusama => CORETIME_KUSAMA_SPEC,
            Self::CoretimeWestend => CORETIME_WESTEND_SPEC,
            Self::CollectivesPolkadot => COLLECTIVES_POLKADOT_SPEC,
            Self::CollectivesWestend => COLLECTIVES_WESTEND_SPEC,
            Self::BulletinPolkadot => BULLETIN_POLKADOT_SPEC,
            Self::BulletinPaseo => BULLETIN_PASEO_SPEC,
            _ => panic!("Unsupported chain"),
        }
    }

    pub fn chain_genesis_hash(&self) -> H256 {
        match &self {
            Self::Polkadot => {
                H256::from_str("0x91b171bb158e2d3848fa23a9f1c25182fb8e20313b2c1eb49219da7a70ce90c3")
                    .expect("Invalid genesis hash")
            }
            Self::Kusama => {
                H256::from_str("0xb0a8d493285c2df73290dfb7e61f870f17b41801197a149ca93654499ea3dafe")
                    .expect("Invalid genesis hash")
            }
            Self::Westend => {
                H256::from_str("0xe143f23803ac50e8f6f8e62695d1ce9e4e1d68aa36c1cd2cfd15340213f3423e")
                    .expect("Invalid genesis hash")
            }
            Self::Paseo => {
                H256::from_str("0x374057be67b355151f271ff70c3db98308c62c8adc48dc6724b6a009a1a014fd")
                    .expect("Invalid genesis hash")
            }
            Self::PeoplePolkadot => {
                H256::from_str("0x67fa177a097bfa18f77ea95ab56e9bcdfeb0e5b8a40e46298bb93e16b6fc5008")
                    .expect("Invalid genesis hash")
            }
            Self::PeopleKusama => {
                H256::from_str("0xc1af4cb4eb3918e5db15086c0cc5ec17fb334f728b7c65dd44bfe1e174ff8b3f")
                    .expect("Invalid genesis hash")
            }
            Self::PeopleWestend => {
                H256::from_str("0x1eb6fb0ba5187434de017a70cb84d4f47142df1d571d0ef9e7e1407f2b80b93c")
                    .expect("Invalid genesis hash")
            }
            Self::PeoplePaseo => {
                H256::from_str("0xe6c30d6e148f250b887105237bcaa5cb9f16dd203bf7b5b9d4f1da7387cb86ec")
                    .expect("Invalid genesis hash")
            }
            Self::AssetHubPolkadot => {
                H256::from_str("0x68d56f15f85d3136970ec16946040bc1752654e906147f7e43e9d539d7c3de2f")
                    .expect("Invalid genesis hash")
            }
            Self::AssetHubKusama => {
                H256::from_str("0x48239ef607d7928874027a43a67689209727dfb3d3dc5e5b03a39bdc2eda771a")
                    .expect("Invalid genesis hash")
            }
            Self::AssetHubWestend => {
                H256::from_str("0x67f9723393ef76214df0118c34bbbd3dbebc8ed46a10973a8c969d48fe7598c9")
                    .expect("Invalid genesis hash")
            }
            Self::AssetHubPaseo => {
                H256::from_str("0xd6eec26135305a8ad257a20d003357284c8aa03d0bdb2b357ab0a22371e11ef2")
                    .expect("Invalid genesis hash")
            }
            Self::BridgeHubPolkadot => {
                H256::from_str("0xdcf691b5a3fbe24adc99ddc959c0561b973e329b1aef4c4b22e7bb2ddecb4464")
                    .expect("Invalid genesis hash")
            }
            Self::BridgeHubKusama => {
                H256::from_str("0x00dcb981df86429de8bbacf9803401f09485366c44efbf53af9ecfab03adc7e5")
                    .expect("Invalid genesis hash")
            }
            Self::CoretimePolkadot => {
                H256::from_str("0xefb56e30d9b4a24099f88820987d0f45fb645992416535d87650d98e00f46fc4")
                    .expect("Invalid genesis hash")
            }
            Self::CoretimeKusama => {
                H256::from_str("0x638cd2b9af4b3bb54b8c1f0d22711fc89924ca93300f0caf25a580432b29d050")
                    .expect("Invalid genesis hash")
            }
            Self::CoretimeWestend => {
                H256::from_str("0xf938510edee7c23efa6e9db74f227c827a1b518bffe92e2f6c9842dc53d38840")
                    .expect("Invalid genesis hash")
            }
            Self::CollectivesPolkadot => {
                H256::from_str("0x46ee89aa2eedd13e988962630ec9fb7565964cf5023bb351f2b6b25c1b68b0b2")
                    .expect("Invalid genesis hash")
            }
            Self::CollectivesWestend => {
                H256::from_str("0x713daf193a6301583ff467be736da27ef0a72711b248927ba413f573d2b38e44")
                    .expect("Invalid genesis hash")
            }
            Self::BulletinPolkadot => {
                H256::from_str("0x2761c95259d59e55ae3daf756c1413b46e45a5a2987299f8ef8e5d8e4776cbc4")
                    .expect("Invalid genesis hash")
            }
            Self::BulletinPaseo => {
                H256::from_str("0xe101f0fa4627d29a257645e02be86d80378fea1a2bf8fa6a918d150ebc760a59")
                    .expect("Invalid genesis hash")
            }

            _ => panic!("Unsupported chain"),
        }
    }

    pub fn chain_state_root_hash(&self) -> H256 {
        match &self {
            Self::Polkadot => get_state_root_hash(POLKADOT_SPEC),
            Self::Kusama => get_state_root_hash(KUSAMA_SPEC),
            Self::Westend => get_state_root_hash(WESTEND_SPEC),
            Self::Paseo => get_state_root_hash(PASEO_SPEC),
            Self::PeoplePolkadot => get_state_root_hash(PEOPLE_POLKADOT_SPEC),
            Self::PeopleKusama => get_state_root_hash(PEOPLE_KUSAMA_SPEC),
            Self::PeopleWestend => get_state_root_hash(PEOPLE_WESTEND_SPEC),
            Self::PeoplePaseo => get_state_root_hash(PEOPLE_PASEO_SPEC),
            Self::AssetHubPolkadot => get_state_root_hash(ASSET_HUB_POLKADOT_SPEC),
            Self::AssetHubKusama => get_state_root_hash(ASSET_HUB_KUSAMA_SPEC),
            Self::AssetHubWestend => get_state_root_hash(ASSET_HUB_WESTEND_SPEC),
            Self::AssetHubPaseo => get_state_root_hash(ASSET_HUB_PASEO_SPEC),
            Self::BridgeHubPolkadot => get_state_root_hash(BRIDGE_HUB_POLKADOT_SPEC),
            Self::BridgeHubKusama => get_state_root_hash(BRIDGE_HUB_KUSAMA_SPEC),
            Self::CoretimePolkadot => get_state_root_hash(CORETIME_POLKADOT_SPEC),
            Self::CoretimeKusama => get_state_root_hash(CORETIME_KUSAMA_SPEC),
            Self::CoretimeWestend => get_state_root_hash(CORETIME_WESTEND_SPEC),
            Self::CollectivesPolkadot => get_state_root_hash(COLLECTIVES_POLKADOT_SPEC),
            Self::CollectivesWestend => get_state_root_hash(COLLECTIVES_WESTEND_SPEC),
            Self::BulletinPolkadot => get_state_root_hash(BULLETIN_POLKADOT_SPEC),
            Self::BulletinPaseo => get_state_root_hash(BULLETIN_PASEO_SPEC),
            _ => panic!("Unsupported chain"),
        }
    }

    pub fn account_format(&self) -> u16 {
        match &self {
            Self::Polkadot
            | Self::AssetHubPolkadot
            | Self::PeoplePolkadot
            | Self::CoretimePolkadot
            | Self::CollectivesPolkadot
            | Self::BridgeHubPolkadot
            | Self::BulletinPolkadot => 0,
            Self::Kusama
            | Self::AssetHubKusama
            | Self::PeopleKusama
            | Self::CoretimeKusama
            | Self::BridgeHubKusama => 2,
            Self::Westend
            | Self::AssetHubWestend
            | Self::PeopleWestend
            | Self::CoretimeWestend
            | Self::CollectivesWestend => 42,
            Self::Paseo | Self::AssetHubPaseo | Self::PeoplePaseo | Self::BulletinPaseo => 42,
            _ => panic!("Unsupported chain"),
        }
    }

    pub fn _account_format(&self) -> u16 {
        match &self {
            Self::Polkadot => get_ss58_format(POLKADOT_SPEC),
            Self::Kusama => get_ss58_format(KUSAMA_SPEC),
            Self::Westend => get_ss58_format(WESTEND_SPEC),
            Self::Paseo => get_ss58_format(PASEO_SPEC),
            Self::PeoplePolkadot => get_ss58_format(PEOPLE_POLKADOT_SPEC),
            Self::PeopleKusama => get_ss58_format(PEOPLE_KUSAMA_SPEC),
            Self::PeopleWestend => get_ss58_format(PEOPLE_WESTEND_SPEC),
            Self::PeoplePaseo => get_ss58_format(PEOPLE_PASEO_SPEC),
            Self::AssetHubPolkadot => get_ss58_format(ASSET_HUB_POLKADOT_SPEC),
            Self::AssetHubKusama => get_ss58_format(ASSET_HUB_KUSAMA_SPEC),
            Self::AssetHubWestend => get_ss58_format(ASSET_HUB_WESTEND_SPEC),
            Self::AssetHubPaseo => get_ss58_format(ASSET_HUB_PASEO_SPEC),
            _ => panic!("Unsupported chain"),
        }
    }

    pub fn token_symbol(&self) -> &'static str {
        match &self {
            Self::Polkadot
            | Self::AssetHubPolkadot
            | Self::PeoplePolkadot
            | Self::CoretimePolkadot
            | Self::CollectivesPolkadot
            | Self::BridgeHubPolkadot
            | Self::BulletinPolkadot => "DOT",
            Self::Kusama
            | Self::AssetHubKusama
            | Self::PeopleKusama
            | Self::CoretimeKusama
            | Self::BridgeHubKusama => "KSM",
            Self::Westend
            | Self::AssetHubWestend
            | Self::PeopleWestend
            | Self::CoretimeWestend
            | Self::CollectivesWestend => "WND",
            Self::Paseo | Self::AssetHubPaseo | Self::PeoplePaseo | Self::BulletinPaseo => "PAS",
            _ => panic!("Unsupported chain"),
        }
    }

    pub fn _token_symbol(&self) -> String {
        match &self {
            Self::Polkadot => get_symbol(POLKADOT_SPEC),
            Self::Kusama => get_symbol(KUSAMA_SPEC),
            Self::Westend => get_symbol(WESTEND_SPEC),
            Self::Paseo => get_symbol(PASEO_SPEC),
            Self::PeoplePolkadot => get_symbol(PEOPLE_POLKADOT_SPEC),
            Self::PeopleKusama => get_symbol(PEOPLE_KUSAMA_SPEC),
            Self::PeopleWestend => get_symbol(PEOPLE_WESTEND_SPEC),
            Self::PeoplePaseo => get_symbol(PEOPLE_PASEO_SPEC),
            Self::AssetHubPolkadot => get_symbol(ASSET_HUB_POLKADOT_SPEC),
            Self::AssetHubKusama => get_symbol(ASSET_HUB_KUSAMA_SPEC),
            Self::AssetHubWestend => get_symbol(ASSET_HUB_WESTEND_SPEC),
            Self::AssetHubPaseo => get_symbol(ASSET_HUB_PASEO_SPEC),
            _ => panic!("Unsupported chain"),
        }
    }

    pub fn token_decimals(&self) -> u32 {
        match &self {
            Self::Polkadot
            | Self::AssetHubPolkadot
            | Self::PeoplePolkadot
            | Self::CoretimePolkadot
            | Self::CollectivesPolkadot
            | Self::BridgeHubPolkadot
            | Self::BulletinPolkadot => 10,
            Self::Kusama
            | Self::AssetHubKusama
            | Self::PeopleKusama
            | Self::CoretimeKusama
            | Self::BridgeHubKusama => 12,
            Self::Westend
            | Self::AssetHubWestend
            | Self::PeopleWestend
            | Self::CoretimeWestend
            | Self::CollectivesWestend => 12,
            Self::Paseo | Self::AssetHubPaseo | Self::PeoplePaseo | Self::BulletinPaseo => 10,
            _ => panic!("Unsupported chain"),
        }
    }

    /// Target number of blocks this parachain is expected to author per relay chain slot
    /// (`BLOCK_PROCESSING_VELOCITY` from the runtime source in milli units).
    pub fn block_processing_velocity(&self) -> u64 {
        match &self {
            Self::AssetHubPolkadot
            | Self::AssetHubKusama
            | Self::AssetHubPaseo
            | Self::AssetHubWestend
            | Self::PeoplePolkadot
            | Self::PeoplePaseo
            | Self::PeopleWestend => 3000,
            Self::PeopleKusama
            | Self::CollectivesWestend
            | Self::CoretimeWestend
            | Self::BulletinPolkadot
            | Self::BulletinPaseo => 1000,
            Self::BridgeHubPolkadot
            | Self::BridgeHubKusama
            | Self::CoretimePolkadot
            | Self::CoretimeKusama
            | Self::CollectivesPolkadot => 500,
            _ => panic!("Unsupported chain"),
        }
    }

    /// Number of blocks each session is expected to take
    /// (`Period`/`PERIOD` = `6 * HOURS` in the runtime source).
    ///
    /// `HOURS` is a block count, and its base differs per runtime: People Polkadot and
    /// People Paseo take it from `parachains_common` (12s blocks, 300/hour), all others
    /// from a 6s-block base (600/hour). It is *not* scaled by `block_processing_velocity`,
    /// so the real session duration is `duration_bn * slot_duration_ms`.
    pub fn duration_bn(&self) -> u64 {
        match &self {
            Self::PeoplePolkadot
            | Self::PeoplePaseo
            | Self::BridgeHubPolkadot
            | Self::BridgeHubKusama
            | Self::CoretimePolkadot
            | Self::CoretimeKusama
            | Self::CoretimeWestend
            | Self::CollectivesPolkadot
            | Self::CollectivesWestend => 6 * 300,
            Self::AssetHubPolkadot
            | Self::AssetHubKusama
            | Self::AssetHubPaseo
            | Self::AssetHubWestend
            | Self::PeopleKusama
            | Self::PeopleWestend
            | Self::BulletinPolkadot
            | Self::BulletinPaseo => 6 * 600,
            _ => panic!("Unsupported chain"),
        }
    }

    pub fn _token_decimals(&self) -> u32 {
        match &self {
            Self::Polkadot => get_decimals(POLKADOT_SPEC),
            Self::Kusama => get_decimals(KUSAMA_SPEC),
            Self::Westend => get_decimals(WESTEND_SPEC),
            Self::Paseo => get_decimals(PASEO_SPEC),
            Self::PeoplePolkadot => get_decimals(PEOPLE_POLKADOT_SPEC),
            Self::PeopleKusama => get_decimals(PEOPLE_KUSAMA_SPEC),
            Self::PeopleWestend => get_decimals(PEOPLE_WESTEND_SPEC),
            Self::PeoplePaseo => get_decimals(PEOPLE_PASEO_SPEC),
            Self::AssetHubPolkadot => get_decimals(ASSET_HUB_POLKADOT_SPEC),
            Self::AssetHubKusama => get_decimals(ASSET_HUB_KUSAMA_SPEC),
            Self::AssetHubWestend => get_decimals(ASSET_HUB_WESTEND_SPEC),
            Self::AssetHubPaseo => get_decimals(ASSET_HUB_PASEO_SPEC),
            _ => panic!("Unsupported chain"),
        }
    }

    pub fn is_relay_chain(&self) -> bool {
        matches!(
            self,
            Self::Polkadot | Self::Kusama | Self::Paseo | Self::Westend
        )
    }

    pub fn is_para_chain(&self) -> bool {
        matches!(
            self,
            Self::AssetHubPolkadot
                | Self::PeoplePolkadot
                | Self::CoretimePolkadot
                | Self::CollectivesPolkadot
                | Self::BridgeHubPolkadot
                | Self::BulletinPolkadot
                | Self::AssetHubKusama
                | Self::PeopleKusama
                | Self::CoretimeKusama
                | Self::BridgeHubKusama
                | Self::AssetHubWestend
                | Self::PeopleWestend
                | Self::CoretimeWestend
                | Self::CollectivesWestend
                | Self::AssetHubPaseo
                | Self::PeoplePaseo
                | Self::BulletinPaseo
        )
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Polkadot => "Polkadot",
            Self::Kusama => "Kusama",
            Self::Westend => "Westend",
            Self::Paseo => "Paseo",
            Self::AssetHubPolkadot => "Polkadot Hub",
            Self::BridgeHubPolkadot => "Polkadot Bridge",
            Self::PeoplePolkadot => "Polkadot People",
            Self::AssetHubKusama => "Kusama Hub",
            Self::BridgeHubKusama => "Kusama Bridge",
            Self::PeopleKusama => "Kusama People",
            Self::AssetHubPaseo => "Paseo Hub",
            Self::BridgeHubPaseo => "Paseo Bridge",
            Self::PeoplePaseo => "Paseo People",
            Self::AssetHubWestend => "Westend Hub",
            Self::BridgeHubWestend => "Westend Bridge",
            Self::PeopleWestend => "Westend People",
            Self::CoretimePolkadot => "Polkadot Coretime",
            Self::CollectivesPolkadot => "Polkadot Collectives",
            Self::CoretimeKusama => "Kusama Coretime",
            Self::CoretimeWestend => "Westend Coretime",
            Self::CollectivesWestend => "Westend Collectives",
            Self::BulletinPolkadot => "Polkadot Bulletin",
            Self::BulletinPaseo => "Paseo Bulletin",
        }
    }

    pub fn as_str_long(&self) -> &'static str {
        match self {
            Self::Polkadot => "Polkadot",
            Self::Kusama => "Kusama",
            Self::Westend => "Westend",
            Self::Paseo => "Paseo",
            Self::AssetHubPolkadot => "Asset Hub Polkadot",
            Self::BridgeHubPolkadot => "Bridge Hub Polkadot",
            Self::PeoplePolkadot => "People Polkadot",
            Self::AssetHubKusama => "Asset Hub Kusama",
            Self::BridgeHubKusama => "Bridge Hub Kusama",
            Self::PeopleKusama => "People Kusama",
            Self::AssetHubPaseo => "Asset Hub Paseo",
            Self::BridgeHubPaseo => "Bridge Hub Paseo",
            Self::PeoplePaseo => "People Paseo",
            Self::AssetHubWestend => "Asset Hub Westend",
            Self::BridgeHubWestend => "Bridge Hub Westend",
            Self::PeopleWestend => "People Westend",
            Self::CoretimePolkadot => "Coretime Polkadot",
            Self::CollectivesPolkadot => "Collectives Polkadot",
            Self::CoretimeKusama => "Coretime Kusama",
            Self::CoretimeWestend => "Coretime Westend",
            Self::CollectivesWestend => "Collectives Westend",
            Self::BulletinPolkadot => "Bulletin Polkadot",
            Self::BulletinPaseo => "Bulletin Paseo",
        }
    }

    pub fn as_str_short(&self) -> &'static str {
        match self {
            Self::Polkadot => "Polkadot",
            Self::Kusama => "Kusama",
            Self::Westend => "Westend",
            Self::Paseo => "Paseo",
            Self::AssetHubPolkadot => "AHP",
            Self::BridgeHubPolkadot => "BHP",
            Self::PeoplePolkadot => "PP",
            Self::AssetHubKusama => "AHK",
            Self::BridgeHubKusama => "BHK",
            Self::PeopleKusama => "PK",
            Self::AssetHubPaseo => "AHP",
            Self::BridgeHubPaseo => "BHP",
            Self::PeoplePaseo => "PP",
            Self::AssetHubWestend => "AHW",
            Self::BridgeHubWestend => "BHW",
            Self::PeopleWestend => "PW",
            Self::CoretimePolkadot => "CTP",
            Self::CollectivesPolkadot => "CLP",
            Self::CoretimeKusama => "CTK",
            Self::CoretimeWestend => "CTW",
            Self::CollectivesWestend => "CLW",
            Self::BulletinPolkadot => "BP",
            Self::BulletinPaseo => "BP",
        }
    }

    pub fn chain_name(&self) -> String {
        self.as_str_long().to_lowercase().replace(' ', "-")
    }

    pub fn system_name(&self) -> String {
        let full = self.as_str_long();
        if self.is_relay_chain() {
            return full.to_string();
        }

        let relay_name = self.relay_chain().as_str();
        full.strip_prefix(relay_name)
            .or_else(|| full.strip_suffix(relay_name))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| full.to_string())
    }

    pub fn legacy_name(&self) -> String {
        match self {
            Self::AssetHubPolkadot => "statemint".to_string(),
            Self::AssetHubKusama => "statemine".to_string(),
            Self::AssetHubWestend => "westmint".to_string(),
            _ => self.chain_name(),
        }
    }

    pub fn log_block_hash_explorer(&self, block_hash: H256) {
        let config = CONFIG.clone();
        let hash = format!("{:#x}", block_hash);
        if let Some(url) = config.explorer_url(&self.chain_name(), &hash) {
            info!("{url}");
        };
    }

    /// The accounts of the signers of the chain, the ones of the chain, or the global signer.
    pub fn signer_account_ids(&self) -> Vec<AccountId32> {
        let config = CONFIG.clone();
        for chain in config.chains.iter() {
            for (chain_name, chain_config) in chain {
                if self == chain_name {
                    let accounts = chain_config.signer_account_ids();
                    if !accounts.is_empty() {
                        return accounts;
                    }
                }
            }
        }
        config.signer_account_id().into_iter().collect()
    }

    /// The first signer of the chain.
    pub fn signer_account_id(&self) -> Result<AccountId32, Error> {
        self.signer_account_ids()
            .into_iter()
            .next()
            .ok_or(Error::SignerNotDefined)
    }

    pub fn is_qrcode_enabled(&self) -> bool {
        let config = CONFIG.clone();
        for chain in config.chains.iter() {
            for (chain_name, chain_config) in chain {
                if self == chain_name {
                    return if chain_config.has_signers() {
                        chain_config.is_qrcode_enabled()
                    } else {
                        config.is_qrcode_enabled()
                    };
                }
            }
        }
        config.is_qrcode_enabled()
    }
}

impl std::fmt::Display for SupportedRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for SupportedRuntime {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "polkadot" => Ok(SupportedRuntime::Polkadot),
            "kusama" => Ok(SupportedRuntime::Kusama),
            "paseo" => Ok(SupportedRuntime::Paseo),
            "westend" => Ok(SupportedRuntime::Westend),
            "asset_hub_polkadot" => Ok(SupportedRuntime::AssetHubPolkadot),
            "bridge_hub_polkadot" => Ok(SupportedRuntime::BridgeHubPolkadot),
            "people_polkadot" => Ok(SupportedRuntime::PeoplePolkadot),
            "asset_hub_kusama" => Ok(SupportedRuntime::AssetHubKusama),
            "bridge_hub_kusama" => Ok(SupportedRuntime::BridgeHubKusama),
            "people_kusama" => Ok(SupportedRuntime::PeopleKusama),
            "asset_hub_paseo" => Ok(SupportedRuntime::AssetHubPaseo),
            "bridge_hub_paseo" => Ok(SupportedRuntime::BridgeHubPaseo),
            "people_paseo" => Ok(SupportedRuntime::PeoplePaseo),
            "asset_hub_westend" => Ok(SupportedRuntime::AssetHubWestend),
            "bridge_hub_westend" => Ok(SupportedRuntime::BridgeHubWestend),
            "people_westend" => Ok(SupportedRuntime::PeopleWestend),
            "coretime_polkadot" => Ok(SupportedRuntime::CoretimePolkadot),
            "collectives_polkadot" => Ok(SupportedRuntime::CollectivesPolkadot),
            "coretime_kusama" => Ok(SupportedRuntime::CoretimeKusama),
            "coretime_westend" => Ok(SupportedRuntime::CoretimeWestend),
            "collectives_westend" => Ok(SupportedRuntime::CollectivesWestend),
            "bulletin_polkadot" => Ok(SupportedRuntime::BulletinPolkadot),
            "bulletin_paseo" => Ok(SupportedRuntime::BulletinPaseo),
            _ => Err(Error::UnsupportedChain(s.to_string())),
        }
    }
}

fn get_state_root_hash(chain_specs: &str) -> H256 {
    let spec: serde_json::Result<Value> = serde_json::from_str(chain_specs);
    match spec {
        Ok(json) => {
            let state_root = json["genesis"]["stateRootHash"]
                .as_str()
                .expect("chain spec does not contain state root hash");
            H256::from_str(state_root).expect("invalid state root hash")
        }
        Err(err) => panic!("Failed to parse JSON: {}", err),
    }
}

fn get_ss58_format(chain_specs: &str) -> u16 {
    let spec: serde_json::Result<Value> = serde_json::from_str(chain_specs);
    match spec {
        Ok(json) => {
            let value = json["properties"]["ss58Format"]
                .as_u64()
                .expect("chain spec does not contain ss58Format");
            value as u16
        }
        Err(err) => panic!("Failed to parse JSON: {}", err),
    }
}

fn get_symbol(chain_specs: &str) -> String {
    let spec: serde_json::Result<Value> = serde_json::from_str(chain_specs);
    match spec {
        Ok(json) => {
            let value = json["properties"]["tokenSymbol"]
                .as_str()
                .expect("chain spec does not contain tokenSymbol");
            value.to_string()
        }
        Err(err) => panic!("Failed to parse JSON: {}", err),
    }
}

fn get_decimals(chain_specs: &str) -> u32 {
    let spec: serde_json::Result<Value> = serde_json::from_str(chain_specs);
    match spec {
        Ok(json) => {
            let value = json["properties"]["tokenDecimals"]
                .as_u64()
                .expect("chain spec does not contain tokenDecimals");
            value as u32
        }
        Err(err) => panic!("Failed to parse JSON: {}", err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELAY_CHAINS: [SupportedRuntime; 4] = [
        SupportedRuntime::Polkadot,
        SupportedRuntime::Kusama,
        SupportedRuntime::Paseo,
        SupportedRuntime::Westend,
    ];

    #[test]
    fn every_relay_chain_launched_has_an_asset_hub() {
        for relay in RELAY_CHAINS {
            assert!(relay.is_relay_chain());
            let asset_hub = relay.asset_hub_runtime().unwrap();
            assert!(asset_hub.is_asset_hub());
            assert!(asset_hub.is_para_chain());
            assert!(!asset_hub.is_relay_chain());
        }
    }

    fn supported_chains() -> Vec<SupportedRuntime> {
        RELAY_CHAINS
            .into_iter()
            .flat_map(|relay| std::iter::once(relay).chain(relay.default_system_chains()))
            .collect()
    }

    #[test]
    fn every_chain_launched_is_supported_by_the_runtime_functions() {
        // These functions panic on a chain they don't know
        for chain in supported_chains() {
            assert!(!chain.chain_specs().is_empty(), "{chain}");
            let _ = chain.chain_genesis_hash();
            let _ = chain.chain_state_root_hash();
            let _ = chain.account_format();
            assert!(!chain.token_symbol().is_empty(), "{chain}");
            let _ = chain.token_decimals();
            if chain.is_para_chain() {
                assert!(chain.duration_bn() > 0, "{chain}");
                assert!(chain.block_processing_velocity() > 0, "{chain}");
            }
        }
    }

    #[test]
    fn the_default_system_chains_are_para_chains() {
        for relay in RELAY_CHAINS {
            for chain in relay.default_system_chains() {
                assert!(chain.is_para_chain());
                assert_eq!(chain.relay_chain(), relay);
            }
        }
        assert!(!SupportedRuntime::Kusama.is_para_chain());
    }
}
