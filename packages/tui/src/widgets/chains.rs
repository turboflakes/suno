use crate::bridge::subscribe::{subscribe_best_block, subscribe_finalized_block};
use crate::utils::create_rpc_client_from_config;
use crate::widgets::scrollbar::render_scrollbar;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Rect},
    style::{Modifier, Styled},
    text::{Line, Span, Text},
    widgets::{Block, Cell, Padding, Row, StatefulWidget, Table, TableState, Widget},
};
use sp_arithmetic::Permill;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use subxt::{lightclient::LightClient, utils::H256, OnlineClient};
use suno_actions::{Action, SystemAction};
use suno_config::{CustomConfig, SupportedRuntime, CONFIG};
use suno_primitives::{
    aura::Deposit,
    display::{create_progress_bar_by_millis, format_millis, get_elapsed_millis},
    key::AccountBytes,
    network::ConnectionState,
    BlockHash, BlockNumber, Chain, Epoch, Era,
};
use suno_theme::Theme;
use tokio::sync::mpsc::UnboundedSender;
use tracing::debug;

type ChainKey = SupportedRuntime;

#[derive(Debug, Default)]
pub struct ChainsList {
    chains: HashMap<ChainKey, Chain>,
    chains_order: Vec<ChainKey>,
    table_state: TableState,
    is_active: bool,
    theme: Theme,
}

impl ChainsList {
    pub fn add_chain(&mut self, chain: Chain) {
        let key = chain.key();
        if !self.chains.contains_key(&key) {
            self.chains_order.push(key);
        }
        self.chains.insert(key, chain);
    }

    pub fn set_best_block(&mut self, chain_key: &ChainKey, block_number: BlockNumber) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if chain.best_block() != block_number {
                chain.set_best_block(block_number);
                chain.set_best_block_ts(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_millis(),
                );
                return true;
            }
        }
        false
    }

    pub fn set_finalized_block(
        &mut self,
        chain_key: &ChainKey,
        block_number: BlockNumber,
        block_hash: BlockHash,
    ) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if chain.finalized_block() != block_number {
                chain.set_finalized_block(block_number);
                chain.set_finalized_block_hash(Some(block_hash));
                chain.set_finalized_block_ts(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_millis(),
                );
                return true;
            }
        }
        false
    }

    pub fn set_connection_state(&mut self, chain_key: &ChainKey, state: ConnectionState) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if chain.state() != &state {
                chain.set_state(state);
                return true;
            }
        }
        false
    }

    /// Returns true when the era changed.
    pub fn set_era(&mut self, chain_key: &ChainKey, data: Era) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            let changed = chain.era().as_ref() != Some(&data);
            chain.set_era(Some(data));
            return changed;
        }
        false
    }

    /// Returns true when the epoch changed.
    pub fn set_epoch(&mut self, chain_key: &ChainKey, data: Epoch) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            let changed = chain.epoch().as_ref() != Some(&data);
            chain.set_epoch(Some(data));
            return changed;
        }
        false
    }

    pub fn set_current_slot(&mut self, chain_key: &ChainKey, block_number: u64, data: u64) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if chain.current_slot() != Some(data) {
                chain.set_current_slot(Some(data));
                chain.set_current_slot_ts(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_millis(),
                );
                chain.add_recent_block(block_number, data);
                return true;
            }
        }
        false
    }

    pub fn set_aura_authorities(&mut self, chain_key: &ChainKey, data: Vec<AccountBytes>) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if let Some(aura) = chain.get_mut_aura() {
                aura.set_authorities(data.clone());
                return true;
            }
        }
        false
    }

    pub fn set_aura_invulnerables(
        &mut self,
        chain_key: &ChainKey,
        data: Vec<AccountBytes>,
    ) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if let Some(aura) = chain.get_mut_aura() {
                aura.set_invulnerables(data);
                return true;
            }
        }
        false
    }

    pub fn set_aura_candidates(
        &mut self,
        chain_key: &ChainKey,
        data: Vec<(AccountBytes, Deposit)>,
    ) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if let Some(aura) = chain.get_mut_aura() {
                aura.set_candidates(data.clone());
                return true;
            }
        }
        false
    }

    pub fn set_session_index(&mut self, chain_key: &ChainKey, data: u32) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if let Some(aura) = chain.get_mut_aura() {
                let changed = aura.current_session_index() != Some(data);
                aura.set_current_session_index(Some(data));
                return changed;
            }
        }
        false
    }

    pub fn set_aura_slot_duration_ms(&mut self, chain_key: &ChainKey, data: u64) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if let Some(aura) = chain.get_mut_aura() {
                aura.set_slot_duration_ms(Some(data));
                return true;
            }
        }
        false
    }

    pub fn set_aura_block_time_ms(&mut self, chain_key: &ChainKey, data: u64) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            if let Some(aura) = chain.get_mut_aura() {
                aura.set_block_time_ms(Some(data));
                return true;
            }
        }
        false
    }

    pub fn set_active_vals(&mut self, chain_key: &ChainKey, counter: u32) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            chain.set_active_vals(counter);
            return true;
        }
        false
    }

    pub fn set_total_vals(&mut self, chain_key: &ChainKey, counter: u32) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            chain.set_total_vals(counter);
            return true;
        }
        false
    }

    pub fn set_active_noms(&mut self, chain_key: &ChainKey, counter: u32) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            chain.set_active_noms(counter);
            return true;
        }
        false
    }

    pub fn set_total_noms(&mut self, chain_key: &ChainKey, counter: u32) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            chain.set_total_noms(counter);
            return true;
        }
        false
    }

    pub fn set_nominations_quota(&mut self, chain_key: &ChainKey, quota: u32) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            chain.set_nominations_quota(quota);
            return true;
        }
        false
    }

    pub fn set_total_staked(&mut self, chain_key: &ChainKey, value: Permill) -> bool {
        if let Some(chain) = self.chains.get_mut(chain_key) {
            chain.set_total_staked_pm(value);
            return true;
        }
        false
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn _get_chain_by_key(&self, chain_key: ChainKey) -> Option<&Chain> {
        self.chains.get(&chain_key)
    }

    pub fn get_chain_by_key_cloned(&self, chain_key: ChainKey) -> Option<Chain> {
        self.chains.get(&chain_key).cloned()
    }

    // Helper method to get chain by table index
    pub fn get_chain_by_index(&self, index: usize) -> Option<&Chain> {
        self.chains_order
            .get(index)
            .and_then(|key| self.chains.get(key))
    }

    pub fn get_chain_by_index_cloned(&self, index: usize) -> Option<Chain> {
        self.get_chain_by_index(index).cloned()
    }

    /// Returns an iterator of chains in display order
    pub fn chains_iter(&self) -> impl Iterator<Item = &Chain> {
        self.chains_order
            .iter()
            .filter_map(move |key| self.chains.get(key))
    }

    pub fn _get_selected_ref(&self) -> Option<&Chain> {
        self.table_state
            .selected()
            .and_then(|i| self.get_chain_by_index(i))
    }

    /// Initialize OnlineClients for each configured chain.
    pub async fn on_init(&mut self, tx: UnboundedSender<Action>) {
        let config = CONFIG.clone();
        let mut relay_lc: Option<(SupportedRuntime, LightClient)> = None;
        for chain in config.chains.iter() {
            for (runtime, chain_config) in chain {
                let (rpc_client, new_relay_lc) =
                    match create_rpc_client_from_config(runtime, chain_config, relay_lc.clone())
                        .await
                    {
                        Ok(result) => result,
                        Err(err) => {
                            Self::error(&tx, err);
                            continue;
                        }
                    };

                relay_lc = new_relay_lc.or(relay_lc);

                let client = match OnlineClient::<CustomConfig>::from_rpc_client(rpc_client).await {
                    Ok(client) => client,
                    Err(err) => {
                        Self::error(&tx, err.into());
                        continue;
                    }
                };

                let mut chain = Chain::new(*runtime, client);
                if let Err(err) = chain.validate_genesis() {
                    Self::error(&tx, err.into());
                }
                self.add_chain(chain.clone());
                if chain.is_validated() {
                    subscribe_best_block(&chain, tx.clone());
                    subscribe_finalized_block(&chain, tx.clone());
                }
            }
        }
        self.init_table();
    }

    fn error(tx: &UnboundedSender<Action>, err: Box<dyn std::error::Error>) {
        tx.send(Action::System(SystemAction::Error(err.to_string())))
            .expect("Failed to send error message");
    }

    pub fn subscribe_best_block(&self, chain: &Chain, tx: UnboundedSender<Action>) {
        subscribe_best_block(chain, tx);
    }

    pub fn subscribe_finalized_block(&self, chain: &Chain, tx: UnboundedSender<Action>) {
        subscribe_finalized_block(chain, tx);
    }

    pub fn move_down(&mut self) -> Option<Chain> {
        if let Some(selected) = self.table_state.selected() {
            if selected == self.chains.len() - 1 {
                self.table_state.select_first();
            } else {
                self.table_state.scroll_down_by(1);
            }
            self.table_state
                .selected()
                .and_then(|i| self.get_chain_by_index_cloned(i))
        } else {
            None
        }
    }

    pub fn move_up(&mut self) -> Option<Chain> {
        if let Some(selected) = self.table_state.selected() {
            if selected == 0 {
                let i = self.chains.len() - 1;
                self.table_state.select(Some(i));
            } else {
                self.table_state.scroll_up_by(1);
            }
            self.table_state
                .selected()
                .and_then(|i| self.get_chain_by_index_cloned(i))
        } else {
            None
        }
    }

    pub fn init_table(&mut self) {
        if !self.chains.is_empty() {
            self.table_state.select(Some(0));
        }
    }

    pub fn set_active(&mut self, active: bool) {
        self.is_active = active;
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn get_selected(&self) -> Option<Chain> {
        self.table_state
            .selected()
            .and_then(|i| self.get_chain_by_index_cloned(i))
    }

    /// Selects the chain selected, or else the first one, whose runtime is accepted by `filter`.
    /// Returns its runtime.
    pub fn select_first_where(
        &mut self,
        filter: impl Fn(SupportedRuntime) -> bool,
    ) -> Option<SupportedRuntime> {
        let accepts = |key: &ChainKey| filter(self.chains.get(key).map_or(*key, |c| c.runtime()));
        // The chain selected is kept when it is accepted
        let selected = self
            .table_state
            .selected()
            .filter(|i| self.chains_order.get(*i).is_some_and(accepts));
        let index = selected.or_else(|| self.chains_order.iter().position(accepts))?;
        self.table_state.select(Some(index));
        self.chains_order.get(index).copied()
    }

    pub fn get_chain_by_runtime(&self, runtime: SupportedRuntime) -> Option<Chain> {
        self.get_chain_by_key_cloned(runtime)
    }

    pub fn get_api_and_block_hash(
        &self,
        runtime: SupportedRuntime,
    ) -> Option<(OnlineClient<CustomConfig>, H256)> {
        let chain = self.get_chain_by_runtime(runtime)?;

        if !chain.is_connected() {
            debug!("Chain {} not connected", runtime);
            return None;
        }

        let block_hash = chain.block_hash()?;
        Some((chain.client().clone(), block_hash))
    }

    pub fn update_connection_state(
        &mut self,
        chain_key: &ChainKey,
        connection_state: ConnectionState,
    ) -> bool {
        self.set_connection_state(chain_key, connection_state)
    }

    pub fn update_best_block(&mut self, chain_key: &ChainKey, block_number: BlockNumber) -> bool {
        self.set_best_block(chain_key, block_number)
    }

    pub fn update_finalized_block(
        &mut self,
        chain_key: &ChainKey,
        block_number: BlockNumber,
        block_hash: BlockHash,
    ) -> bool {
        self.set_finalized_block(chain_key, block_number, block_hash)
    }

    pub fn update_era(&mut self, chain_key: &ChainKey, era: Era) -> bool {
        self.set_era(chain_key, era)
    }

    pub fn update_epoch(&mut self, chain_key: &ChainKey, epoch: Epoch) -> bool {
        self.set_epoch(chain_key, epoch)
    }

    pub fn update_current_slot(
        &mut self,
        chain_key: &ChainKey,
        block_number: BlockNumber,
        current_slot: u64,
    ) -> bool {
        self.set_current_slot(chain_key, block_number, current_slot)
    }

    pub fn update_aura_invulnerables(
        &mut self,
        chain_key: &ChainKey,
        invulnerables: Vec<AccountBytes>,
    ) -> bool {
        self.set_aura_invulnerables(chain_key, invulnerables)
    }

    pub fn update_aura_authorities(
        &mut self,
        chain_key: &ChainKey,
        authorities: Vec<AccountBytes>,
    ) -> bool {
        self.set_aura_authorities(chain_key, authorities)
    }

    pub fn update_aura_candidates(
        &mut self,
        chain_key: &ChainKey,
        candidates: Vec<(AccountBytes, Deposit)>,
    ) -> bool {
        self.set_aura_candidates(chain_key, candidates)
    }

    pub fn update_session_index(&mut self, chain_key: &ChainKey, index: u32) -> bool {
        self.set_session_index(chain_key, index)
    }

    pub fn update_aura_slot_duration_ms(
        &mut self,
        chain_key: &ChainKey,
        slot_duration_ms: u64,
    ) -> bool {
        self.set_aura_slot_duration_ms(chain_key, slot_duration_ms)
    }

    pub fn update_aura_block_time_ms(&mut self, chain_key: &ChainKey, block_time_ms: u64) -> bool {
        self.set_aura_block_time_ms(chain_key, block_time_ms)
    }

    pub fn update_active_validators(&mut self, chain_key: &ChainKey, count: u32) -> bool {
        self.set_active_vals(chain_key, count)
    }

    pub fn update_total_validators(&mut self, chain_key: &ChainKey, count: u32) -> bool {
        self.set_total_vals(chain_key, count)
    }

    pub fn update_active_nominators(&mut self, chain_key: &ChainKey, count: u32) -> bool {
        self.set_active_noms(chain_key, count)
    }

    pub fn update_total_nominators(&mut self, chain_key: &ChainKey, count: u32) -> bool {
        self.set_total_noms(chain_key, count)
    }

    pub fn update_nominations_quota(&mut self, chain_key: &ChainKey, quota: u32) -> bool {
        self.set_nominations_quota(chain_key, quota)
    }

    pub fn update_total_staked(&mut self, chain_key: &ChainKey, value: Permill) -> bool {
        self.set_total_staked(chain_key, value)
    }
}

impl Widget for &mut ChainsList {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;

        let block = Block::new()
            .set_style(theme.block.pane_header(self.is_active))
            .padding(Padding::symmetric(0, 1));

        // When launched for a network, e.g. `suno polkadot`, the system chains are listed without
        // the name of the relay chain, e.g. `Asset Hub`
        let is_network = CONFIG.network().is_some();

        let rows = self.chains_iter().map(|chain| {
            let name = if is_network {
                chain.runtime().system_name()
            } else {
                chain.runtime().to_string()
            };
            let elapsed = get_elapsed_millis(chain.finalized_block_ts());
            let progress = create_progress_bar_by_millis(elapsed, 6);

            Row::new(vec![
                Text::from(""),
                Text::from(format!("{}{}", chain.state(), name)),
                Text::from(format!("#{}", chain.best_block())).alignment(Alignment::Right),
                Text::from(format!("#{}", chain.finalized_block())).alignment(Alignment::Right),
                Text::from(progress.to_string()).alignment(Alignment::Right),
                Text::from(format_millis(elapsed, false, false)).alignment(Alignment::Right),
                Text::from(""),
            ])
        });

        let widths = [
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(6),
            Constraint::Length(3),
            Constraint::Length(1),
        ];

        let title = "chains";
        let title_span = if self.is_active {
            Span::raw(format!(" {} ", title)).style(
                theme
                    .paragraph
                    .header(true)
                    .add_modifier(Modifier::REVERSED),
            )
        } else {
            Span::raw(format!("{} ", title))
        };

        let header_cells = vec![
            Cell::from(""),
            Cell::from(Line::from(title_span)),
            Cell::from(Text::from("best").alignment(Alignment::Right)),
            Cell::from(Text::from("finalized").alignment(Alignment::Right)),
            Cell::from(""),
            Cell::from(""),
            Cell::from(""),
        ];

        let table = Table::new(rows, widths)
            .block(block)
            .header(Row::new(header_cells).set_style(theme.table.header(self.is_active)))
            .style(theme.table.base)
            .row_highlight_style(theme.table.row_highlight(self.is_active))
            .highlight_symbol(theme.table.highlight_symbol(self.is_active));

        StatefulWidget::render(table, area, buf, &mut self.table_state);

        // Render scrollbar when active
        if self.is_active && self.chains.len() >= area.height.saturating_sub(2) as usize {
            let scrollbar_area = Rect {
                x: area.x + area.width.saturating_sub(1),
                y: area.y + 1,
                width: 1,
                height: area.height.saturating_sub(2),
            };
            if let Some(row_index) = self.table_state.selected() {
                render_scrollbar(theme, row_index, self.chains.len(), scrollbar_area, buf);
            }
        }
    }
}
