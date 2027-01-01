# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
- Add collators view section and support on all system chains see PR [#66](https://github.com/turboflakes/suno/pull/66)
- Add `collator` and `non_transfer` proxy types see PR [#70](https://github.com/turboflakes/suno/pull/70)
- Add window tabs and copyable log entries see PR [#71](https://github.com/turboflakes/suno/pull/71)
- Add dynamic navigation, commands (`/add_validator`, `/add_collator`, `/add_nominator`, `/add_proxy_account` and `/remove_*`), inline validators/collators filter, clipboard copy/paste and keybinding chords (`ctrl+x`) see PR [#72](https://github.com/turboflakes/suno/pull/72)
- Add features that can be toggled from the TUI and saved in the prefs file, with pinned validators/collators (`space`) and `show_all_validators` see PR [#72](https://github.com/turboflakes/suno/pull/72)
- Add multiple proxy accounts per chain (`signers`), saved in the prefs file see PR [#72](https://github.com/turboflakes/suno/pull/72)
- Add builtin themes `Tokyo Night`, `Polkadot Dark`, `Polkadot Light`, `Kusama` see PR [#73](https://github.com/turboflakes/suno/pull/73)
- Add nominators view section with validator candidates, target drafts, and the `/nominate` command see PR [#74](https://github.com/turboflakes/suno/pull/74)
- Add authority discovery key to the collator session keys, and staking proxy support to set/purge session keys on People and Bulletin Polkadot see PR [#88](https://github.com/turboflakes/suno/pull/88)
- Add optional lightclient database feature
- Fix status of all validators not being fetched
- Update subxt to 0.51.1 with smoldot v9.0.0 and smoldot-light v7.0.0
- Update CI to refresh metadata and chain-specs artifacts from all supported chains
- Update chain-specs
- polkadot/2008000
- asset-hub-polkadot/2008000
- people-polkadot/2008000
- bridge-hub-polkadot/2008000
- coretime-polkadot/2008000
- collectives-polkadot/2008000
- bulletin-polkadot/2008000
- kusama/2008000
- asset-hub-kusama/2008000
- people-kusama/2008000
- bridge-hub-kusama/2008000
- coretime-kusama/2008000
- paseo/2005005
- asset-hub-paseo/2005006
- people-paseo/2005005
- bulletin-paseo/2005005
- westend/1027001
- asset-hub-westend/1027001
- people-westend/1027001
- coretime-westend/1027001
- collectives-westend/1027001

## [0.9.0] - 2026-09-26
- Add dynamic theme switching with `ctrl+t` see PR [#64](https://github.com/turboflakes/suno/pull/64)
- Add builtin themes `Dracula`, `Borland`, `Homebrew`, `Monokai Remastered`, `Polkadot Light` and move `Nightrun` theme example as builtin PR [#64](https://github.com/turboflakes/suno/pull/64)
- Update chain-specs

## [0.8.0] - 2026-09-15
- Fix AHP transaction signing for runtime 2005000 see PR [#54](https://github.com/turboflakes/suno/pull/54)
- Improve performance see PR [#45](https://github.com/turboflakes/suno/pull/45)
- Update chain-specs
- polkadot/2005000
- asset-hub-polkadot/2005000
- people-polkadot/2005000
- asset-hub-paseo/2005002
- people-paseo/2005002
- westend/1025000
- asset-hub-westend/1025000
- people-westend/1025000

## [0.7.0] - 2026-09-02
- Update chain-specs
- Update metadata polkadot/2004000
- Update metadata asset-hub-polkadot/2004000
- Update metadata people-polkadot/2004000

## [0.6.1] - 2026-08-27
- Increase subscription timeout
- Update chain-specs
- Update metadata asset-hub-westend/1024002

## [0.6.0] - 2026-08-12
- Add support for smoldot see PR [#23](https://github.com/turboflakes/suno/pull/23)
- Add binary updates support see PR [#28](https://github.com/turboflakes/suno/pull/28)
- Replace log for tracing see PR [#28](https://github.com/turboflakes/suno/pull/28)
- Add `enable_check_update` feature see PR [#30](https://github.com/turboflakes/suno/pull/30)
- Add CLI subcommands to ease initialization without the need for static config files see PR [#31](https://github.com/turboflakes/suno/pull/31)
- Add Chain-specs and Metadata QR codes to update Polkadot Vault see PR [#32](https://github.com/turboflakes/suno/pull/32)
- Add timeouts on subscriptions to ease reconnection

## [0.5.0] - 2026-07-17
- Add support for Polkadot-Vault see PR [#20](https://github.com/turboflakes/suno/pull/20)
- Update paseo genesis hash
- Add Multi-proxy setup, different proxy for each network
- Add keybinding `ctrl+m` to mask or unmask hosts, see PR [#21](https://github.com/turboflakes/suno/pull/21)
- Add validator table columns configuration, see PR [#22](https://github.com/turboflakes/suno/pull/22)
- Update metadata polkadot/2003000
- Update metadata asset-hub-polkadot/2003001
- Update metadata people-polkadot/2003000
- Update metadata kusama/2003000
- Update metadata asset-hub-kusama/2003000
- Update metadata people-kusama/2003000
- Update metadata paseo/2003001
- Update metadata asset-hub-paseo/2004000
- Update metadata people-paseo/2004000
- Update metadata westend/1024001
- Update metadata asset-hub-westend/1024001
- Update metadata people-westend/1024001

## [0.4.1] - 2026-06-02
- Review `has_keys` and `has_queued_keys` descriptions and only show next keys when set

## [0.4.0] - 2026-06-01
- Add support for custom commands defined in the configuration file `config.yaml`. Read implemendation details at [PR7](https://github.com/turboflakes/suno/pull/7)
- Implement _Proof_ support for `/set_keys` on all networks
- Remove `/set_keys_async` and `/purge_keys_async`. All staking operations are now on Asset Hub by default, meaning `/set_keys` and `/purge_keys` are executed on AH,
- NonTransfer proxy on the Relay chain is no longer required.
- The validator `host` is now visible when custom commands are configured.
- Update metadata polkadot/2002001
- Update metadata asset-hub-polkadot/2002001
- Update metadata people-polkadot/2001002
- Update metadata kusama/2002000
- Update metadata asset-hub-kusama/2002000
- Update metadata people-kusama/2002000
- Update metadata paseo/2002002
- Update metadata asset-hub-paseo/2002002
- Update metadata people-paseo/2002002
- Update metadata westend/1022003
- Update metadata asset-hub-westend/1022005
- Update metadata people-westend/1022003

## [0.3.0] - 2026-03-23
- Add support for StakingOperator and make commands `/set_keys_async`, `/purge_keys_async` available
- Update metadata polkadot/2001001
- Update metadata asset-hub-polkadot/2001001
- Update metadata people-polkadot/2001001
- Update metadata westend/1022001
- Update metadata asset-hub-westend/1022001
- Update metadata people-westend/1022001
 
## [0.2.0] - 2026-03-19
- Add support for default builtin themes [`Suno Dark`, `Suno Light`] and user specific Custom Themes.
- Add CLI support for custom `--config-path` and `--proxy-path`.
- Change explorer configuration section to support only `url`.
- Add `install.sh` script to download and install latest version with optional default configuration.

## [0.1.1] - 2026-03-17
- Support Polkadot, Kusama, Paseo and Westend networks all at once on the same view;
- General network stats. Block height, era and epoch progress.
- Total validators and total nominators (active vs waiting).
- Network total staked percentage.
- Validator status, identity and Live Points
- Total nominators, Total stake, Self stake, Bonded, Unbonding, Unlocked. Display payee.
- Active vs Next commission. Current and Queued session keys;
- Validate and display proxy type for each stash.
- Autocomplete, select or filter commands (extrinsics) based on proxy type context.
- Support for `/bond`, `/bond_extra`, `/unbond`, `/rebond`, `/withdraw_unbonded`, `/validate`, `/chill`, `/set_keys`, `/purge_keys`, `/set_keys_async`, `/purge_keys_async`.
- Verify and sign call_data. Display and log transaction progress.
- Update metadata polkadot/2000007
- Update metadata asset-hub-polkadot/2000007
- Update metadata people-polkadot/2000007
- Update metadata kusama/2001000
- Update metadata asset-hub-kusama/2001000
- Update metadata people-kusama/2001000
- Update metadata westend/1022000
- Update metadata asset-hub-westend/1022000
- Update metadata people-kusama/1022000
