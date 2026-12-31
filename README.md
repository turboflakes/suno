# suno &middot; [![latest commit](https://github.com/turboflakes/suno/actions/workflows/dev.yml/badge.svg)](https://github.com/turboflakes/suno/actions/workflows/dev.yml) ![latest release](https://github.com/turboflakes/suno/actions/workflows/create_release.yml/badge.svg)

<p align="center">
  <img src="https://github.com/turboflakes/suno/blob/main/assets/suno-github-header.webp?raw=true">
</p>

`suno` -- Yet another way to manage **Su**bstrate **N**ode **O**perations from your terminal. `suno` is a terminal user interface to monitor live data and manage your own or third-party nodes. It supports [Polkadot](https://polkadot.com/), [Kusama](https://kusama.network/), [Paseo](https://paseo.site/), and Westend networks.

## Why use `suno`

As a node operator, to manage your own or third-party validators and collators from the terminal.

As a nominator you can just as easily check, draft and update the validators you nominate.

<p align="center">
    <img alt="suno-dark" src="https://github.com/turboflakes/suno/blob/main/assets/suno-dark-qrcode.gif?raw=true" />
</p>

## Features
- [&check;] Support Polkadot, Kusama, Paseo and Westend networks all at once on the same view;
- [&check;] General network stats. Block height, era and epoch progress.
- [&check;] Window tabs, inline filter, pin validators or collators, copy and paste addresses from the clipboard.
- [&check;] Add and remove validators, nominators, collators and proxy accounts from the TUI. Preferences are saved in a local prefs file.
- [&check;] Total validators and total nominators (active vs waiting).
- [&check;] Network total staked percentage.
- [&check;] Validator status, identity and **Live Points**
- [&check;] Total nominators, Total stake, Self stake, Bonded, Unbonding, Unlocked. Display payee.
- [&check;] Active vs Next commission. Current and Queued session keys;
- [&check;] Validate and display supported proxy types for each stash.
- [&check;] Collators view with node status, deposit, session keys, last block and next slot. Grouped or listed view.
- [&check;] View nomination targets, search or filter for validator candidates, staking status with live updates.
- [&check;] Autocomplete, select or filter commands (extrinsics) based on proxy type context.
- [&check;] Support [commands](#commands-supported-per-proxy-type) for most of **Staking Operations**, **Collator Operations** as well as **Rotate session keys** on all supported system chains (Asset Hub, People, Bridge Hub, Collectives, Coretime, Bulletin)
- [&check;] Verify and sign call_data. Display and log transaction progress.
- [&check;] Builtin themes [`Suno Dark`, `Suno Light`, `Nightrun`, `Dracula`, `Borland`, `Homebrew`, `Kusama`, `Monokai Remastered`, `Monokai Pro Light`, `Polkadot Classic`, `Polkadot Dark`, `Polkadot Light`, `Tokyo Night`]. Load user specific **custom themes**. View and switch themes live.
- [&check;] Define and **run** user-specific commands linked to each configured validator.
- [&check;] Explicitly **use** advanced builtin commands: `calls/rotate_and_set_keys`, `calls/has_keys`, `calls/has_queued_keys`.
- [&check;] Execute custom commands locally or remotely.
- [&check;] Valid QR codes for Chain-specs, Metadata and Signing to work with **Polkadot Vault**.
- [&check;] Support **Multi-proxy** setup, several proxy accounts per chain
- [&check;] Use **Smoldot** as the default network connection type.
- [&check;] New release notification and updates within the TUI or CLI.

### Implementation constraints / goals
 - Runs on the terminal.
 - No backend APIs. No indexers.
 - Users are free to choose the network type, Light Client ([Smoldot](https://github.com/paritytech/smoldot)) or any Trusted Provider (Local, Private or Public RPC node).
 - Proxy-Only operations, with the following proxy types supported:
    - _Staking_ or _StakingOperator_ on Asset Hub. And specifically for Polkadot, also on People and Bulletin chains.
    - _Collator_ or _NonTransfer_ on all¹ system chains.

¹ Bulletin chain does not support _Collator_ or _NonTransfer_ proxies.

## Installation

**Note: Binary release available for Linux and macOS**

#### Option 1
Download and extract the latest binary from GitHub [Releases](https://github.com/turboflakes/suno/releases).

#### Option 2
Alternatively, run the bash script in [/scripts/install.sh](https://raw.githubusercontent.com/turboflakes/suno/refs/heads/main/scripts/install.sh) with the command below:

```bash
curl -fsSL https://raw.githubusercontent.com/turboflakes/suno/main/scripts/install.sh | bash
```
The script downloads the latest release, extracts it, and installs the binary into the `$HOME/suno` directory by default. It prompts you to change the directory as well as asking if a default configuration file is required.

An example of the instructions presented:
```bash
❯ curl -fsSL https://raw.githubusercontent.com/turboflakes/suno/main/scripts/install.sh | bash
> Enter SUNO installation path [default: /Users/paulo/suno]: 
✔︎ Output directory /Users/paulo/suno
✔︎ Downloading suno v0.6.0
suno-aarch64-apple-darwin.ta 100%[===========================================>]  16.31M  51.9MB/s    in 0.3s    
suno-aarch64-apple-darwin.ta 100%[===========================================>]      99  --.-KB/s    in 0s      
✔︎ Checksum verified
✔︎ Existing binary backed up to /Users/paulo/suno/suno.backup
✔︎ Checking if suno exists: total 143456
-rwxr-xr-x  1 paulo  staff  55553008 12 Aug 20:59 suno
-rw-r--r--  1 paulo  staff  17100191 12 Aug 21:00 suno-aarch64-apple-darwin.tar.gz
-rw-r--r--  1 paulo  staff        99 12 Aug 21:00 suno-aarch64-apple-darwin.tar.gz.sha256
✔︎ Successfully installed suno v0.6.0 at /Users/paulo/suno/suno
> Would you like to install the DEFAULT configuration file? [y/N]: N
✔︎ Configuration skipped
✔︎ Installation complete
— Enjoy suno v0.6.0
```

## Usage 
#### Option 1

_The easy path, first time user or just run it on the go._

Let's say you operate validator `1LfAfKweyPjXs4JkKW4AxHPTe7pu4w4HjcZbEtB6a8vMqkd` on the Polkadot Network through the staking proxy `14E5nqKAp3oAJcmzgZhUD2RcptBeUBScxKHgJKU4HPNcKVf3` configured in [Polkadot Vault](https://github.com/novasamatech/parity-signer).

From your favourite terminal, run:
```bash
suno polkadot -v 1LfAfKweyPjXs4JkKW4AxHPTe7pu4w4HjcZbEtB6a8vMqkd -p 14E5nqKAp3oAJcmzgZhUD2RcptBeUBScxKHgJKU4HPNcKVf3
```

That's it, **suno** will open a TUI, start syncing, and give you access to all the essential staking and session key management features you already know about. No configuration files, no built-in RPCs, and all network connections are handled via light clients. Signing is performed using air-gapped QR codes, with transaction confirmation handled through your [Polkadot Vault](https://github.com/novasamatech/parity-signer).
If you have a list of validators on some public site, just use the URL: 
```bash
suno kusama -u <VALIDATORS_URL> -p 14E5nqKAp3oAJcmzgZhUD2RcptBeUBScxKHgJKU4HPNcKVf3
```

If your list is private, also provide the Personal Access Token via `--pat <PERSONAL_ACCESS_TOKEN>`. 

**suno** will just run and work.

#### Option 2
_For advanced users who prefer a more static configuration._

Start with the default configuration file provided during installation and customize it to your needs. If `config.yaml` is located in a different directory than the **suno** binary, provide the path with the `--config-path` flag, eg. `suno --config-path ~/suno/suno-custom-config.yaml`. For all configuration options, have a look at the [configuration](#configuration) section below.

### CLI options and commands

Type `suno --help` , to know about all flags available:

```bash
suno --help
Yet another way to manage Substrate Node Operations from your terminal.

Usage: suno [OPTIONS] [COMMAND]

Commands:
  update    Update SUNO latest or specified version for your host platform
  polkadot  Launch SUNO in light client mode on Polkadot
  kusama    Launch SUNO in light client mode on Kusama
  paseo     Launch SUNO in light client mode on Paseo
  westend   Launch SUNO in light client mode on Westend
  help      Print this message or the help of the given subcommand(s)

Options:
  -c, --config-path <FILE>             Sets a custom config file path. [default: .config.yaml]
  -p, --proxy-account <PROXY_ADDRESS>  Sets a global proxy account used by Polkadot Vault.
      --proxy-path <FILE>              Sets a global proxy account file path. [default: .proxy_account.json]
      --vault-secret-path <FILE>       Sets a global vault secret file path.
  -h, --help                           Print help
  -V, --version                        Print version
```

Or to know the options available under a specific subcommand:

```bash
suno polkadot --help
Launch SUNO in light client mode on Polkadot

Usage: suno polkadot [OPTIONS]

Options:
  -v, --validators <STASH_ADDRESS>...  Validator stash addresses. Specify one or multiple addresses (e.g. stash_1,stash_2,stash_3).
  -u, --validators-url <URL>           Validator source URL for stash addresses.
      --pat <PAT>                      Personal Access Token for the validators source URL.
  -p, --proxy-account <PROXY_ADDRESS>  Proxy account used by Polkadot Vault.
  -h, --help
```

### TUI list of keybindings

```bash
'tab' to input focus, to command autocomplete or just to navigate between pane sections
'esc' to close popup, go back, or unfocus from input field
'ctrl+e' to show list of enabled commands for the selected validator
'ctrl+x' followed by 'v', 'n', 'c' or 'p' to add a validator, nominator, collator or proxy account
'ctrl+x' followed by 'a' to copy the selected account address
'space' to pin or unpin the selected validator or collator, or to add/remove a nominator target
'ctrl+f' or start typing to filter validators, collators or candidates
'ctrl+v' to toggle between grouped and listed view
'ctrl+o' to show the features and switch them on or off
'shift+ctrl+c' to copy to the clipboard
'left / right' to switch the chain while the commands of a chain are shown
'ctrl+w' to switch window
'ctrl+m' to mask or unmask hosts
'ctrl+t' to show the list of available themes
'ctrl+h / ctrl+l / left / right' to navigate between pane sections
'ctrl+j / ctrl+k / up / down' to select a chain, validator, or extrinsic depending on the highlighted area
'ctrl+c' to quit suno
```

### Polkadot Vault, Chain Specs and Metadata upload

Full compatibility is provided with Polkadot Vault, allowing you to keep your Proxy accounts offline at all times. Transactions are signed in an air-gapped environment using QR codes.

**suno** also provides the required Chain Specs and Metadata for each supported chain, allowing you to keep the networks in Polkadot Vault up to date. It is recommended to use a dedicated key that is not used for transactions to sign these updates. Note that using unsigned updates is strongly discouraged.

The key used to sign updates can be configured in `config.yaml` using the following:

```
vault:
  secret_path: "keys/.vault_private.seed"
```

<p align="center">
    <img alt="suno-nightrun" src="https://github.com/turboflakes/suno/blob/main/assets/suno-nightrun-metadata.gif?raw=true" />
</p>

## Configuration

Chains, Validators, RPCs, Custom Commands, Themes, are all available via a config file. Here is a full example [.config.example.yaml](https://raw.githubusercontent.com/turboflakes/suno/refs/heads/main/.config.example.yaml), showing all available options:

```yaml
chains:
  - polkadot:
      validators:
        - "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY"
        - "1LfAfKweyPjXs4JkKW4AxHPTe7pu4w4HjcZbEtB6a8vMqkd"
        
  - asset_hub_polkadot:
      signer:
        proxy_account: "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY"
        
  - people_polkadot:
      
  - kusama:
      validators:
        - stash: "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY"
          ssh: # optional, if configured all commands are executed via ssh, otherwise local
            host: 192.0.2.100
            user: suno_user
            # port: 22 # optional, default 22
            # identity: "~/.ssh/id_ed25519" # optional, falls back to SSH agent
          commands:
            - name: Rotate and Set keys
              uses: "calls/rotate_and_set_keys"

            - name: Has session keys
              uses: "calls/has_keys"

            - name: Has queued session keys
              uses: "calls/has_queued_keys"

            - name: Restart service
              cmd: /restart
              run: systemctl restart the-node-01.service

            - name: Upgrade node binary
              cmd: /upgrade {version}
              run: ~/update_stable_node.sh {version}
              
  - asset_hub_kusama:
      
  - paseo:
      rpc_url: "__WSS_PASEO_RPC_PROVIDER__"
      validators:
        [
          "1LfAfKweyPjXs4JkKW4AxHPTe7pu4w4HjcZbEtB6a8vMqkd",
          "13iiwNL7mzjuS4KxXEHQ2Csx8fETishXWKzeeCfHCig6j2dd",
        ]
  - asset_hub_paseo:
      rpc_url: "__WSS_PASEO_HUB_RPC_PROVIDER__"
      signer:
        proxy_account: "5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty"
        
  - people_paseo:
      rpc_url: "__WSS_PASEO_PEOPLE_RPC_PROVIDER__"

features:
  enable_validators: true
  enable_collators: true
  enable_nominators: true
  enable_proxies: true
  enable_check_update: true
  enable_lightclient_db: true
  show_all_validators: true
  show_all_collators: true
  # validators specific flags
  show_nominators_counter: true
  show_nominators_stake: true
  show_own_stake: true
  show_commission: false
  show_payee: true
  # collators specific flags
  show_deposit: true
  show_last_block: true
  show_next_slot: true
  # validators/collators flags
  show_keys: true
  
themes:
  active: "Suno Dark"
  path: "./themes"

signer: # global signer configuration, overridden by chain-specific signer config
  proxy_account: "5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty"
  # proxy_path: "keys/.proxy_private.json"

# vault:
#   secret_path: "keys/.vault_private.seed"

logs:
  file_path: "logs/suno.log"
  
# explorer:
#   url: "https://polkadot.js.org/apps/?rpc=wss://{chain}.rpc.turboflakes.io#/explorer/query/{block_hash}"
    # A few other explorers commented out below
    # url: "https://dev.papi.how/explorer/{block_hash}#networkId=localhost&endpoint=wss://{chain}.rpc.turboflakes.io"
    # url: "https://polkadot.chainconsole.com/apps/?rpc=wss://{chain}.rpc.turboflakes.io#/explorer/query/{block_hash}"
```

### Signer Account (Proxy-Only)
To operate and execute extrinsics onchain, a proxy account must be set-up for the accounts listed in the configuration file. On Asset Hub, a proxy of type `Staking` (short form as visualized in the tool `[S]`), `StakingOperator` `[SO]` or `NonTransfer` is required for validators and nominators. For collators, a `Collator` proxy (candidacy and bond calls) or `NonTransfer` (also session keys) is required on the respective system chain. 

For validators that also collate (Metanodes), a `Staking` or `StakingOperator` proxy can also set or purge the session keys on the system chains that allow it, see ² below.

### Commands supported per Proxy Type
  NOTE: Each `suno` command is intrinsically dependant on its availability within the runtime

- **[S] Staking**
  - `/bond`
  - `/bond_extra`
  - `/unbond`
  - `/rebond`
  - `/withdraw_unbonded`
  - `/set_payee`
  - `/validate`
  - `/chill`
  - `/nominate`
  - `/set_keys`²
  - `/purge_keys`²
  - `/rotate_and_set_keys`¹

- **[SO] StakingOperator**
  - `/validate`
  - `/chill`
  - `/set_keys`²
  - `/purge_keys`²
  - `/rotate_and_set_keys`¹

- **[C] Collator**
  - `/register_as_candidate`
  - `/leave_intent`
  - `/update_bond`
  - `/take_candidate_slot`

- **[NT] NonTransfer**
  - All the staking commands on Asset Hub
  - `/set_keys`, `/purge_keys` and all the collator commands on the system chains
  
¹ Requires explicit configuration for each validator in the config file.

² `/set_keys` and `/purge_keys` with a `Staking` or `StakingOperator` proxy are also available on the system chains that allow it (Asset Hub, People and Bulletin, depending on the chain).

### Signing and Multi-Proxy Accounts configuration

You have two options for signing transactions: either by using Polkadot Vault (recommended) with air-gapped QR codes, or by using a proxy account configured in a local JSON file exported from [PJS](https://polkadot.js.org/extension/).

You can also configure multiple proxy accounts for different chains using the signer section in the configuration file, or configure a single proxy account that is shared across all chains.

Proxy accounts can also be added or removed from the TUI (`ctrl+x p` or the `/add_proxy_account` and `/remove_proxy_account` commands, typed or scanned from Polkadot Vault). A chain can have several, and `suno` signs with the first one holding a proxy type allowed to make the call. These are saved per chain in the prefs file `.config.local.<network>.yaml` (e.g. `.config.local.polkadot.yaml`), together with pinned validators/collators, features and the active theme.

<p align="center">
    <img alt="suno-dark" src="https://github.com/turboflakes/suno/blob/main/assets/suno-dark.gif?raw=true" />
</p>

#### Option 1
The `proxy_account` field accepts a proxy account address, allowing `suno` to sign transactions via Polkadot Vault. `suno` generates the call data as QR codes and requests access to your webcam to scan the signed QR code from Polkadot Vault.

Add the signer section to your config file as a global setting or as a chain-specific setting:
```yaml
signer:
  proxy_account: "5CfWTDh7XxJ2yrayqQ2aJnnZAH5v5XaF1oJFfH5QCpbfP9v8"
```

Alternatively, you can specify a global proxy account using the `--proxy-account` flag when launching suno from the terminal. For example:
```bash
suno --proxy-account 5CfWTDh7XxJ2yrayqQ2aJnnZAH5v5XaF1oJFfH5QCpbfP9v8
```

#### Option 2
Create a new account on the [PJS](https://polkadot.js.org/extension/) and then click **Export Account**. This will generate a JSON file similar to the one below:
```json
{
  "encoded": "J2FFcPHAY11Pmq/38eqbwfUv9OPitYJs+oYgahBvlagAAAIAAQAAAAgAAAB5o0DwXCWDblsH+9pc++RaBO4fpHBHzUirHFHFE9yS3sDzgAIQjhgvPqJ3ODrMR2gy7vk0VZg1fyirIvmsrfjGbWnOI8YU0joX0tYytroyWaykFKtZJMmE0pNKcJ5dJmDxscbK53Ac+7ld2UdH07yKPXxmPuYNNw3vKx8cg9CdQgifKfzQxHnC+EUpOoHPLwGlHsFEYtIlQtngqd9n",
  "encoding": {
    "content": ["pkcs8", "sr25519"],
    "type": ["scrypt", "xsalsa20-poly1305"],
    "version": "3"
  },
  "address": "5CfWTDh7XxJ2yrayqQ2aJnnZAH5v5XaF1oJFfH5QCpbfP9v8",
  "meta": {
    "genesisHash": "",
    "name": "Bob",
    "whenCreated": 1768916488918
  }
}
```

You can rename the file to `.proxy_account.json`, which is the default filename expected by `suno` and this file should reside alongside the `suno` binary.

Alternatively, you can rename the file and move it to a directory of your choice. Specify its path using the **proxy_path** field under the **signer** section in the configuration file. For example:

```yaml
signer:
  proxy_path: ".proxy_account.json"
```

You can also specify the global proxy account file using the `--proxy-path` flag when calling `suno` from the terminal. For example:
```bash
suno --proxy-path /home/suno/suno-proxy-account.json
```

**NOTE:** If you create a brand new account, don't forget to transfer some funds to it and configure the appropriate proxy types for the target stash accounts you want to manage with `suno`. This can be done using any other tool in the Polkadot ecosystem that supports proxy management.

### Custom Commands

Custom commands are user defined commands or a composition of builtin commands. These are defined in the `config.yaml` file and tied to each configured `stash`. 

<p align="center">
    <img alt="suno-dark" src="https://github.com/turboflakes/suno/blob/main/assets/suno-nightrun.gif?raw=true" />
</p>

There are two types of custom commands:

#### 1. **_Shell_**
User defined commands that are executed on the terminal, can call simple shell commands or bash script files, basically any program that can run in the terminal. As long as the configured commands e.g. `/service_restart`, `/upgrade`, `/reboot` do not clash with existing ones, they can be named anything. 

####  2. **_Uses_**
Custom calls that are builtin, but is up to the user to enable them. These can be a composition of extrinsics and RPC calls, e.g. a unique command to rotate session keys and automatically set those keys, or a simple command to check if the X host has the current session keys. Currently these special commands are: 

- Use `calls/rotate_and_set_keys` to rotate and set session keys as a single operation (requires a proxy to be already set up).
- Use `calls/has_keys` to check whether the host has the next session keys.
- Use `calls/has_queued_keys` to check whether the host has the queued session keys.

**NOTE**: `curl` must be available on the host machine for RPC calls to execute successfully.

Below is how you can define custom commands in the `config.yaml`:

```
    validators:
        - stash: "5GTD7ZeD823BjpmZBCSzBQp7cvHR1Gunq7oDkurZr9zUev2n"
          host_rpc: 127.0.0.1:9944 # optional, used in curl RPC calls and falls back to 127.0.0.1:9944 

          ssh: # optional, if configured all commands are executed via SSH, otherwise local
            host: 192.0.2.100
            user: suno_user
            # port: 22 # optional, default 22
            # identity: "~/.ssh/id_ed25519" # optional, falls back to SSH agent

          commands:
            - name: "Test custom commands"
              cmd: /echo
              run: "echo 'hello world' > hello.txt"

            - name: "Restart service"
              cmd: /restart
              run: "systemctl restart the-node-01.service"

            - name: "Rotate and set keys"
              uses: "calls/rotate_and_set_keys"
```

### Change or Build your own **theme**

`Suno Dark`, `Suno Light`, `Nightrun`, `Dracula`, `Borland`, `Homebrew`, `Kusama`, `Monokai Remastered`, `Monokai Pro Light`, `Polkadot Classic`, `Polkadot Dark`, `Polkadot Light` and `Tokyo Night` are built-in, you can cycle through them live with the `ctrl+t` menu, or set one as the default via the configuration file.

To create your own **theme**, pick one of the ones available in the [/themes](https://github.com/turboflakes/suno/tree/main/themes) directory, copy and rename it, adjust the colors as you please. The filename will serve as the theme name. Under the **themes** section in the configuration file (see below), specify the new theme name and adjust the directory path as needed; it should point to the custom themes folder.

```yaml
themes:
  active: "Blue Sky"
  path: "./themes"
```

When you are done, make a [PR](https://github.com/turboflakes/suno/pulls) with your art, I'll thank you :)

<p align="center">
    <img alt="suno-light" src="https://github.com/turboflakes/suno/blob/main/assets/suno-light.gif?raw=true" />
</p>

## Future / Ideas / Work in Progress
 - [] Pro / Advanced mode to show validators key insight metrics
 - [] Collator metrics
 - [] Support for `/kick` extrinsic
 - [] Support validator rewards

## Development / Build from Source

If you'd like to build from source, first install Rust.

```bash
curl https://sh.rustup.rs -sSf | sh
```

If Rust is already installed run

```bash
rustup update
```

Verify Rust installation by running

```bash
rustc --version
```

Once done, finish installing the support software

```bash
sudo apt install build-essential git clang libclang-dev pkg-config libssl-dev
```

Build `suno` by cloning this repository

```bash
#!/bin/bash
git clone http://github.com/turboflakes/suno
```

Compile `suno` package with Cargo

```bash
#!/bin/bash
cargo build
```

And then run it

```bash
#!/bin/bash
./target/debug/suno
```

Otherwise, recompile the code on changes and run the binary

```bash
#!/bin/bash
cargo watch -x 'run --bin suno'
```

## Collaboration

Have an idea for a new feature, a fix or you found a bug, please open an [issue](https://github.com/turboflakes/suno/issues) or submit a [pull request](https://github.com/turboflakes/suno/pulls).

Any feedback is welcome.

### License

**suno** - The entire code within this repository is licensed under the [Apache License 2.0](./LICENSE).

__

Enjoy `suno`
