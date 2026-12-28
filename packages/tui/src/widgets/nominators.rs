use crate::widgets::input_field::InputFieldWidget;
use crate::widgets::list_focus::ListFocus;
use crate::widgets::validators_detailed_group::{GROUP_HEADER_HEIGHT, PADDING};
use ratatui::widgets::TableState;
use std::collections::{BTreeMap, HashMap, HashSet};
use subxt::utils::AccountId32;
use suno_config::{PinnedNode, SupportedRuntime, CONFIG};
use suno_primitives::{
    balance::Balance,
    identity::Identity,
    key::AccountBytes,
    origin::{Origin, Origins},
    proxy::ProxyKey,
    staking::{Chunk, Nominations, Payee, StakeLedger},
    AccountKey, Nominator,
};
use suno_theme::Theme;

/// The lists of the nominators main window the rows can be selected on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NominatorsPane {
    #[default]
    Nominators,
    Candidates,
    Targets,
}

impl NominatorsPane {
    /// The lists in the order `tab` moves through them.
    pub const ALL: [Self; 3] = [Self::Nominators, Self::Candidates, Self::Targets];

    pub fn label(self) -> &'static str {
        match self {
            Self::Nominators => "nominators",
            Self::Candidates => "candidates",
            Self::Targets => "targets",
        }
    }
}

/// The nominators listed in the config, one row each.
#[derive(Debug)]
pub struct NominatorsList {
    nominators: HashMap<AccountKey, Nominator>,
    nominators_order: Vec<AccountKey>,
    /// Nominators whose identity was requested already
    identity_requested: HashSet<AccountKey>,
    pub table_state: TableState,
    focus: ListFocus,
    /// The list of the main window the rows are selected on
    pane: NominatorsPane,
    pub candidates_state: TableState,
    pub targets_state: TableState,
    /// Rows of candidates displayed, set when rendered
    pub candidates_height: u16,
    /// Filters the candidates
    filter: InputFieldWidget,
    query: String,
    /// The targets drafted and not submitted yet, by nominator.
    targets_drafted: HashMap<AccountKey, Vec<AccountBytes>>,
    pub scroll_offset: u16,
    viewport_height: u16,
    theme: Theme,
}

impl Default for NominatorsList {
    fn default() -> Self {
        Self {
            nominators: HashMap::new(),
            nominators_order: Vec::new(),
            identity_requested: HashSet::new(),
            table_state: TableState::default(),
            focus: ListFocus::default(),
            pane: NominatorsPane::default(),
            candidates_state: TableState::default(),
            targets_state: TableState::default(),
            candidates_height: 0,
            filter: InputFieldWidget::new_filter(),
            query: String::new(),
            targets_drafted: HashMap::new(),
            scroll_offset: 0,
            viewport_height: 0,
            theme: Theme::default(),
        }
    }
}

impl NominatorsList {
    pub fn filter(&self) -> &InputFieldWidget {
        &self.filter
    }

    /// What is typed in the filter, in lowercase.
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn is_filtered(&self) -> bool {
        !self.query.is_empty()
    }

    /// Edits the filter. When what is typed changes, the candidates start from the top.
    pub fn edit_filter(&mut self, edit: impl FnOnce(&mut InputFieldWidget)) {
        edit(&mut self.filter);
        let query = self.filter.raw_value().to_lowercase();
        if query != self.query {
            self.query = query;
            self.candidates_state = TableState::default();
        }
    }

    /// Moves the selection to the candidates, unless there are none.
    pub fn select_candidates(&mut self, len: usize) {
        if len > 0 {
            self.pane = NominatorsPane::Candidates;
            select_first(&mut self.candidates_state);
        }
    }

    /// Back to the list of nominators, e.g. when the list selected is left with no rows.
    pub fn select_nominators(&mut self) {
        self.pane = NominatorsPane::Nominators;
    }

    /// The targets of the nominator, as drafted if they were changed.
    pub fn draft_targets<'a>(&'a self, nominator: &'a Nominator) -> &'a [AccountBytes] {
        match self.targets_drafted.get(nominator.key()) {
            Some(draft) => draft,
            None => nominator.targets(),
        }
    }

    pub fn has_draft(&self, key: &AccountKey) -> bool {
        self.targets_drafted.contains_key(key)
    }

    /// The targets drafted for the nominator, none when there are no changes.
    pub fn drafted_targets(&self, key: &AccountKey) -> Option<&[AccountBytes]> {
        self.targets_drafted.get(key).map(Vec::as_slice)
    }

    /// Adds `target` to the draft of the nominator selected, or removes it when already there.
    /// Returns false when it can't be added because the draft is full.
    pub fn toggle_target(&mut self, target: AccountBytes, max: Option<u32>) -> bool {
        let Some(nominator) = self.get_selected() else {
            return true;
        };
        let key = nominator.key().clone();
        let mut draft = self.draft_targets(nominator).to_vec();
        if let Some(position) = draft.iter().position(|t| *t == target) {
            draft.remove(position);
        } else if max.is_none_or(|max| draft.len() < max as usize) {
            draft.push(target);
        } else {
            return false;
        }
        self.targets_drafted.insert(key.clone(), draft);
        self.drop_unchanged_draft(&key);
        true
    }

    /// Discards the draft of the nominator.
    pub fn reset_draft(&mut self, key: &AccountKey) {
        self.targets_drafted.remove(key);
    }

    /// A draft with the same targets as on-chain, in any order, has nothing to submit.
    fn drop_unchanged_draft(&mut self, key: &AccountKey) {
        let (Some(draft), Some(nominator)) =
            (self.targets_drafted.get(key), self.nominators.get(key))
        else {
            return;
        };
        let targets = nominator.targets();
        if draft.len() == targets.len() && targets.iter().all(|t| draft.contains(t)) {
            self.targets_drafted.remove(key);
        }
    }

    /// Adds the nominator, or its origins to the one already listed for the same stash.
    fn add(&mut self, nominator: Nominator) {
        let key = nominator.key().clone();
        // A nominator listed from more than one place is listed once, with every origin
        if let Some(listed) = self.nominators.get_mut(&key) {
            for origin in nominator.origins.iter() {
                listed.origins.add(origin);
            }
            return;
        }
        // Keep the order sorted by relay chain (insertion order within a chain), so the
        // nominators of a chain are listed together and the selection order matches the order
        // of the groups displayed.
        let position = self
            .nominators_order
            .partition_point(|k| k.runtime.relay_chain() <= key.runtime.relay_chain());
        self.nominators_order.insert(position, key.clone());
        self.nominators.insert(key, nominator);
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn is_active(&self) -> bool {
        self.focus.is_active()
    }

    pub fn focus(&self) -> ListFocus {
        self.focus
    }

    pub fn set_focus(&mut self, focus: ListFocus) {
        self.focus = focus;
        // The lists below the nominators are only reached from the main window
        if !focus.selects_every_row() {
            self.pane = NominatorsPane::Nominators;
        }
    }

    pub fn pane(&self) -> NominatorsPane {
        self.pane
    }

    /// The next list of the main window, or the previous one, skipping the ones with no rows,
    /// `lens` being the rows of each in the order of `NominatorsPane::ALL`. There is none past
    /// the first one, or past the nominators when there is nothing below them, or when the main
    /// window doesn't drive the selection.
    pub fn next_pane(&self, forward: bool, lens: [usize; 3]) -> Option<NominatorsPane> {
        if self.focus != ListFocus::Main {
            return None;
        }
        let current = self.pane as usize;
        let has_rows = |i: &usize| lens[*i] > 0;
        let next = if forward {
            // After the last list it goes back to the nominators
            (current + 1..lens.len())
                .find(has_rows)
                .or((current > 0).then_some(0))
        } else {
            (0..current).rev().find(has_rows)
        };
        next.map(|i| NominatorsPane::ALL[i])
    }

    /// Moves to the list given by `next_pane`. Returns false when there is none.
    pub fn step_pane(&mut self, forward: bool, lens: [usize; 3]) -> bool {
        let Some(next) = self.next_pane(forward, lens) else {
            return false;
        };
        self.pane = next;
        match self.pane {
            NominatorsPane::Candidates => select_first(&mut self.candidates_state),
            NominatorsPane::Targets => select_first(&mut self.targets_state),
            NominatorsPane::Nominators => {}
        }
        true
    }

    /// Moves the selection from the candidates to the targets, or the other way around, unless
    /// the other list has no rows. Each list keeps its position. Returns false when the
    /// nominators are the list selected.
    pub fn switch_pane(&mut self, lens: [usize; 3]) -> bool {
        if self.focus != ListFocus::Main {
            return false;
        }
        let other = match self.pane {
            NominatorsPane::Nominators => return false,
            NominatorsPane::Candidates => NominatorsPane::Targets,
            NominatorsPane::Targets => NominatorsPane::Candidates,
        };
        if lens[other as usize] > 0 {
            self.pane = other;
            let state = match other {
                NominatorsPane::Targets => &mut self.targets_state,
                _ => &mut self.candidates_state,
            };
            if state.selected().is_none() {
                select_first(state);
            }
        }
        true
    }

    /// Moves the selection of the list below the nominators, which has `len` rows, wrapping
    /// around. Returns false when the nominators are the list selected.
    pub fn move_in_pane(&mut self, down: bool, len: usize) -> bool {
        let state = match self.pane {
            NominatorsPane::Nominators => return false,
            NominatorsPane::Candidates => &mut self.candidates_state,
            NominatorsPane::Targets => &mut self.targets_state,
        };
        if len > 0 {
            let selected = state.selected().unwrap_or(0).min(len - 1);
            let step = if down { 1 } else { len - 1 };
            state.select(Some((selected + step) % len));
        }
        true
    }

    /// The lists below are of the nominator selected, so they start over with another one.
    fn reset_pane_states(&mut self) {
        self.candidates_state = TableState::default();
        self.targets_state = TableState::default();
    }

    pub fn set_viewport_height(&mut self, height: u16) {
        self.viewport_height = height;
    }

    pub fn on_init(&mut self) {
        if !CONFIG.features().nominators_enabled() {
            return;
        }

        for chain in CONFIG.chains().iter() {
            for (runtime, chain_config) in chain {
                if !runtime.is_asset_hub() {
                    continue;
                }
                for node in &chain_config.nominators {
                    self.add(Nominator::new(*runtime, node.stash()));
                }
            }
        }

        // The nominators pinned from the TUI, of the chains configured, unless already listed
        for pinned in CONFIG.pinned_nominators() {
            if pinned.chain.is_asset_hub()
                && CONFIG
                    .chains()
                    .iter()
                    .any(|c| c.contains_key(&pinned.chain))
            {
                self.add(Nominator::with_origin(
                    pinned.chain,
                    pinned.stash,
                    Origin::Pinned,
                ));
            }
        }
        self.table_state
            .select((!self.nominators.is_empty()).then_some(0));
    }

    /// Pins the nominator, or unpins it when it was pinned. The nominators listed by the config
    /// can't be toggled. Returns the new origins of the nominator, if they changed.
    pub fn toggle_pinned(&mut self, key: &AccountKey) -> Option<Origins> {
        let nominator = self.nominators.get_mut(key)?;
        let origins = nominator.origins.toggle()?;
        nominator.origins = origins;
        Some(origins)
    }

    /// Adds a nominator pinned from the TUI. Returns its key, or none when it is already listed.
    pub fn add_pinned(
        &mut self,
        runtime: SupportedRuntime,
        stash: AccountId32,
    ) -> Option<AccountKey> {
        let key = AccountKey::new(runtime, stash);
        match self.nominators.get_mut(&key) {
            Some(listed) if listed.origins.is_pinned() => return None,
            Some(listed) => listed.origins.add(Origin::Pinned),
            None => {
                let selected = self.selected_key();
                self.add(Nominator::with_origin(runtime, stash, Origin::Pinned));
                self.restore_selection(selected);
            }
        }
        Some(key)
    }

    /// Unpins the nominator pinned from the TUI, which is no longer listed unless the config
    /// lists it too. Returns whether it was pinned.
    pub fn remove_pinned(&mut self, runtime: SupportedRuntime, stash: AccountId32) -> bool {
        let key = AccountKey::new(runtime, stash);
        let Some(nominator) = self
            .nominators
            .get_mut(&key)
            .filter(|n| n.origins.is_pinned())
        else {
            return false;
        };
        nominator.origins.remove(Origin::Pinned);
        if !nominator.is_tracked() {
            self.remove(&key);
        }
        true
    }

    /// The nominators pinned from the TUI, to be persisted.
    pub fn get_pinned(&self) -> Vec<PinnedNode> {
        self.nominators_iter()
            .filter(|n| n.origins.is_pinned())
            .map(|n| PinnedNode {
                chain: n.runtime(),
                stash: n.account.stash(),
            })
            .collect()
    }

    /// Removes the nominator from the list.
    pub fn remove(&mut self, key: &AccountKey) {
        let selected = self.selected_key().filter(|selected| selected != key);
        self.nominators.remove(key);
        self.identity_requested.remove(key);
        self.targets_drafted.remove(key);
        self.nominators_order.retain(|k| k != key);
        self.restore_selection(selected);
    }

    pub fn update_stake_ledger(&mut self, key: &AccountKey, ledger: StakeLedger) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.set_ledger(ledger);
        }
    }

    pub fn update_balance(&mut self, key: &AccountKey, balance: Balance) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.account.set_balance(balance);
        }
    }

    pub fn add_amount_to_stake_ledger(&mut self, key: &AccountKey, amount: u128) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.set_ledger(nominator.ledger.with_amount_added(amount));
        }
    }

    pub fn sub_chunk_from_stake_ledger(&mut self, key: &AccountKey, chunk: Chunk) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.set_ledger(nominator.ledger.with_chunk_unbonded(chunk));
        }
    }

    pub fn add_amount_to_balance(&mut self, key: &AccountKey, amount: u128) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.account.add_free_amount(amount);
        }
    }

    pub fn update_identity(&mut self, key: &AccountKey, identity: Identity) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.account.set_identity(Some(identity));
        }
    }

    /// The nominators whose identity wasn't requested yet, by relay chain. The identity is held
    /// on the People chain of the relay chain.
    pub fn get_keys_without_identity_requested(
        &self,
    ) -> HashMap<SupportedRuntime, Vec<AccountKey>> {
        let mut by_relay_chain: HashMap<SupportedRuntime, Vec<AccountKey>> = HashMap::new();
        for nominator in self.nominators_iter() {
            if nominator.identity().is_none() && !self.identity_requested.contains(nominator.key())
            {
                by_relay_chain
                    .entry(nominator.runtime().relay_chain())
                    .or_default()
                    .push(nominator.key().clone());
            }
        }
        by_relay_chain
    }

    pub fn mark_identity_requested(&mut self, keys: &[AccountKey]) {
        self.identity_requested.extend(keys.iter().cloned());
    }

    pub fn update_payee(&mut self, key: &AccountKey, payee: Payee) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.payee = payee;
        }
    }

    pub fn update_nominations(&mut self, key: &AccountKey, nominations: Option<Nominations>) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.set_nominations(nominations);
        }
        self.drop_unchanged_draft(key);
    }

    pub fn add_proxy(&mut self, key: &AccountKey, proxy: ProxyKey) {
        if let Some(nominator) = self.nominators.get_mut(key) {
            nominator.proxies.insert(proxy);
        }
    }

    /// Forgets the proxies of the nominators of the chain `runtime`, e.g. when the proxy accounts
    /// changed, so they are fetched again.
    pub fn clear_proxies(&mut self, runtime: SupportedRuntime) {
        for nominator in self.nominators.values_mut() {
            if nominator.runtime() == runtime {
                nominator.proxies.clear();
            }
        }
    }

    fn selected_key(&self) -> Option<AccountKey> {
        self.table_state
            .selected()
            .and_then(|i| self.nominators_order.get(i))
            .cloned()
    }

    /// Selects `key` again after the order changed, or the first nominator when there is no `key`
    /// or it is gone.
    fn restore_selection(&mut self, key: Option<AccountKey>) {
        let index = key
            .and_then(|key| self.nominators_order.iter().position(|k| *k == key))
            .or_else(|| (!self.nominators_order.is_empty()).then_some(0));
        self.table_state.select(index);
        // Only follow the selection while it is being used, otherwise keep showing the top
        if self.focus.is_active() {
            self.ensure_selection_in_view();
        } else {
            self.scroll_offset = 0;
        }
    }

    pub fn is_listed(&self, nominator_key: &AccountKey) -> bool {
        self.nominators.contains_key(nominator_key)
    }

    pub fn nominators_iter(&self) -> impl Iterator<Item = &Nominator> {
        self.nominators_order
            .iter()
            .filter_map(|key| self.nominators.get(key))
    }

    pub fn is_empty(&self) -> bool {
        self.nominators.is_empty()
    }

    /// Returns true if any of the nominators listed has valid proxies to show.
    pub fn proxies_available(&self) -> bool {
        self.nominators_iter().any(|n| n.has_proxies())
    }

    /// The keys of the nominators of the chain `runtime`.
    pub fn keys_by_runtime(&self, runtime: SupportedRuntime) -> Vec<AccountKey> {
        self.nominators_iter()
            .filter(|n| n.runtime() == runtime)
            .map(|n| n.key().clone())
            .collect()
    }

    /// The validators nominated by the nominators listed under the chain `runtime`, the relay
    /// chain. A validator nominated by more than one nominator is listed once.
    pub fn targets_by_relay_chain(&self, runtime: SupportedRuntime) -> HashSet<AccountBytes> {
        self.nominators_iter()
            .filter(|n| n.runtime().relay_chain() == runtime)
            .filter_map(|n| n.nominations.as_ref())
            .flat_map(|nominations| nominations.targets.iter().copied())
            .collect()
    }

    pub fn get_selected(&self) -> Option<&Nominator> {
        self.nominators
            .get(self.nominators_order.get(self.table_state.selected()?)?)
    }

    pub fn move_down(&mut self) {
        let len = self.nominators_order.len();
        if len == 0 {
            return;
        }
        let selected = self.table_state.selected().unwrap_or(0).min(len - 1);
        // Wrapped around to the beginning, start again from the top
        if selected + 1 >= len {
            self.scroll_offset = 0;
        }
        self.table_state.select(Some((selected + 1) % len));
        self.reset_pane_states();
        self.ensure_selection_in_view();
    }

    pub fn move_up(&mut self) {
        let len = self.nominators_order.len();
        if len == 0 {
            return;
        }
        let selected = self.table_state.selected().unwrap_or(0).min(len - 1);
        self.table_state.select(Some((selected + len - 1) % len));
        self.reset_pane_states();
        self.ensure_selection_in_view();
    }

    /// The nominators by relay chain, as displayed on the main window.
    pub fn get_nominators_grouped_by_runtime(&self) -> BTreeMap<SupportedRuntime, Vec<&Nominator>> {
        let mut grouped: BTreeMap<SupportedRuntime, Vec<&Nominator>> = BTreeMap::new();
        for nominator in self.nominators_iter() {
            grouped
                .entry(nominator.runtime().relay_chain())
                .or_default()
                .push(nominator);
        }
        grouped
    }

    /// Height needed by the main window to display every nominator without scrolling.
    pub fn total_detailed_group_height(&self) -> u16 {
        self.get_nominators_grouped_by_runtime()
            .values()
            .map(|n| GROUP_HEADER_HEIGHT + n.len() as u16 + PADDING)
            .sum()
    }

    /// Scrolls the main window to the selected nominator, if it is not in view.
    pub fn ensure_selection_in_view(&mut self) {
        // Nothing was rendered yet, so there is no viewport to scroll within
        if self.viewport_height == 0 {
            return;
        }
        let selected_y_position = self.selected_y_position();
        if selected_y_position < self.scroll_offset {
            self.scroll_offset = selected_y_position;
        } else if selected_y_position >= self.scroll_offset + self.viewport_height {
            self.scroll_offset = selected_y_position - self.viewport_height + 1;
        }
    }

    /// The row where the selected nominator is displayed on the main window.
    fn selected_y_position(&self) -> u16 {
        let Some(selected) = self.get_selected() else {
            return 0;
        };
        let grouped = self.get_nominators_grouped_by_runtime();
        // Groups get a one row top padding when more than one is displayed
        let top_padding = u16::from(grouped.len() > 1);
        let mut group_y = 0u16;
        for nominators in grouped.values() {
            // Top padding + header + table header
            let first_row = group_y + top_padding + GROUP_HEADER_HEIGHT + 1;
            if let Some(index) = nominators.iter().position(|n| n.key() == selected.key()) {
                return first_row + index as u16;
            }
            group_y =
                group_y.saturating_add(GROUP_HEADER_HEIGHT + nominators.len() as u16 + PADDING);
        }
        0
    }
}

fn select_first(state: &mut TableState) {
    if state.selected().is_none() {
        state.select(Some(0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn nominator(byte: u8) -> Nominator {
        Nominator::new(
            SupportedRuntime::AssetHubKusama,
            AccountId32::from([byte; 32]),
        )
    }

    fn list() -> NominatorsList {
        let mut list = NominatorsList::default();
        list.add(nominator(1));
        list.add(nominator(2));
        list.add(nominator(3));
        list.table_state.select(Some(0));
        list
    }

    #[test]
    fn the_same_stash_is_listed_once() {
        let mut list = list();
        list.add(nominator(2));
        assert_eq!(list.nominators_iter().count(), 3);
    }

    #[test]
    fn the_selection_wraps_around() {
        let mut list = list();
        list.move_up();
        assert_eq!(list.table_state.selected(), Some(2));
        list.move_down();
        assert_eq!(list.table_state.selected(), Some(0));
    }

    #[test]
    fn the_events_update_the_ledger_and_the_balance_of_the_nominator_by_key() {
        let mut list = list();
        let key = nominator(2).key().clone();
        let other = nominator(3).key().clone();
        list.update_stake_ledger(&key, StakeLedger::new(100, 100, vec![]));

        list.add_amount_to_stake_ledger(&key, 50);
        list.sub_chunk_from_stake_ledger(&key, Chunk::new(7, 30));
        list.add_amount_to_balance(&key, 20);

        let updated = list.nominators_iter().find(|n| n.key() == &key).unwrap();
        assert_eq!(updated.ledger.active(), 120);
        assert_eq!(updated.ledger.unlocking(), &[Chunk::new(7, 30)]);
        assert_eq!(updated.free_balance(), 20);
        let untouched = list.nominators_iter().find(|n| n.key() == &other).unwrap();
        assert_eq!(untouched.ledger, StakeLedger::default());
        assert_eq!(untouched.free_balance(), 0);
    }

    #[test]
    fn the_nominations_are_updated_by_key() {
        let mut list = list();
        let key = nominator(2).key().clone();
        let nominations = Nominations {
            targets: vec![[9; 32]],
            submitted_in: 5,
            suppressed: false,
        };
        list.update_nominations(&key, Some(nominations.clone()));
        let updated = list.nominators_iter().find(|n| n.key() == &key).unwrap();
        assert_eq!(updated.nominations, Some(nominations));
        assert!(list
            .nominators_iter()
            .filter(|n| n.key() != &key)
            .all(|n| n.nominations.is_none()));
    }

    #[test]
    fn the_targets_are_nominated_once_by_relay_chain() {
        let mut list = list();
        let key = |byte: u8| nominator(byte).key().clone();
        let nominations = |targets: Vec<[u8; 32]>| Nominations {
            targets,
            submitted_in: 1,
            suppressed: false,
        };
        // Two nominators share a target
        list.update_nominations(&key(1), Some(nominations(vec![[10; 32], [11; 32]])));
        list.update_nominations(&key(2), Some(nominations(vec![[11; 32], [12; 32]])));
        // The third one nominates nothing yet
        list.update_nominations(&key(3), None);

        let targets = list.targets_by_relay_chain(SupportedRuntime::Kusama);
        assert_eq!(targets, HashSet::from([[10; 32], [11; 32], [12; 32]]));
        assert!(list
            .targets_by_relay_chain(SupportedRuntime::Polkadot)
            .is_empty());
    }

    #[test]
    fn the_keys_are_filtered_by_chain() {
        let list = list();
        assert_eq!(
            list.keys_by_runtime(SupportedRuntime::AssetHubKusama).len(),
            3
        );
        assert!(list
            .keys_by_runtime(SupportedRuntime::AssetHubPolkadot)
            .is_empty());
    }

    #[test]
    fn an_empty_list_does_not_move() {
        let mut list = NominatorsList::default();
        list.move_down();
        list.move_up();
        assert_eq!(list.table_state.selected(), None);
        assert!(list.get_selected().is_none());
    }

    #[test]
    fn test_add_pinned_lists_once_and_is_persisted() {
        let mut list = list();
        let stash = AccountId32::from([9; 32]);

        let key = list.add_pinned(SupportedRuntime::AssetHubKusama, stash);
        assert!(key.is_some());
        assert!(list
            .add_pinned(SupportedRuntime::AssetHubKusama, stash)
            .is_none());

        // Only the pinned ones are persisted, not the ones of the config
        let pinned = list.get_pinned();
        assert_eq!(pinned.len(), 1);
        assert_eq!(pinned[0].stash, stash);
    }

    #[test]
    fn test_remove_pinned_only_removes_the_pinned_ones() {
        let mut list = list();
        let stash = AccountId32::from([9; 32]);
        let runtime = SupportedRuntime::AssetHubKusama;

        assert!(!list.remove_pinned(runtime, stash));
        list.add_pinned(runtime, stash);
        assert!(list.remove_pinned(runtime, stash));
        assert!(list.get_pinned().is_empty());
        assert!(!list.remove_pinned(runtime, stash));
    }

    #[test]
    fn the_selection_stays_on_its_nominator_when_one_is_added_before_it() {
        let mut list = list();
        list.table_state.select(Some(1));
        let selected = list.get_selected().unwrap().key().clone();

        // A nominator of a relay chain which is listed first
        list.add_pinned(
            SupportedRuntime::AssetHubPolkadot,
            AccountId32::from([9; 32]),
        );
        let first = list.nominators_iter().next().unwrap();
        assert_eq!(first.runtime(), SupportedRuntime::AssetHubPolkadot);
        assert_eq!(list.get_selected().unwrap().key(), &selected);
    }

    #[test]
    fn the_nominators_are_listed_by_relay_chain() {
        let mut list = list();
        list.add_pinned(
            SupportedRuntime::AssetHubPolkadot,
            AccountId32::from([9; 32]),
        );
        list.add_pinned(SupportedRuntime::AssetHubKusama, AccountId32::from([8; 32]));
        let chains: Vec<_> = list
            .nominators_iter()
            .map(|n| n.runtime().relay_chain())
            .collect();
        let mut sorted = chains.clone();
        sorted.sort();
        assert_eq!(chains, sorted);
    }

    #[test]
    fn the_first_nominator_is_selected_when_the_selected_one_is_removed() {
        let mut list = list();
        let stash = AccountId32::from([9; 32]);
        list.add_pinned(SupportedRuntime::AssetHubKusama, stash);
        let key = AccountKey::new(SupportedRuntime::AssetHubKusama, stash);
        let index = list.nominators_order.iter().position(|k| *k == key);
        list.table_state.select(index);

        assert!(list.remove_pinned(SupportedRuntime::AssetHubKusama, stash));
        assert_eq!(list.table_state.selected(), Some(0));
    }

    #[test]
    fn a_nominator_can_be_in_the_config_and_pinned() {
        let mut list = list();
        let stash = AccountId32::from([2; 32]);

        // Listed by the config, pinning adds the pin
        let key = list.add_pinned(SupportedRuntime::AssetHubKusama, stash);
        assert!(key.is_some());
        assert_eq!(list.nominators_iter().count(), 3);
        let listed = list
            .nominators_iter()
            .find(|n| n.account.stash() == stash)
            .unwrap();
        assert!(listed.origins.is_config() && listed.origins.is_pinned());
        assert_eq!(list.get_pinned().len(), 1);

        // Pinned twice is pinned once
        assert!(list
            .add_pinned(SupportedRuntime::AssetHubKusama, stash)
            .is_none());

        // Unpinning only drops the pin, the config still lists it
        assert!(list.remove_pinned(SupportedRuntime::AssetHubKusama, stash));
        assert_eq!(list.nominators_iter().count(), 3);
        assert!(list.get_pinned().is_empty());
    }

    #[test]
    fn the_origins_of_a_nominator_listed_twice_are_merged() {
        let mut list = list();
        list.add(Nominator::with_origin(
            SupportedRuntime::AssetHubKusama,
            AccountId32::from([1; 32]),
            Origin::Pinned,
        ));
        assert_eq!(list.nominators_iter().count(), 3);
        let listed = list.nominators_iter().next().unwrap();
        assert!(listed.origins.is_config() && listed.origins.is_pinned());
    }

    #[test]
    fn tab_moves_through_the_lists_with_rows_of_the_main_window() {
        let mut list = NominatorsList::default();
        assert!(!list.step_pane(true, [1, 2, 2]));

        list.set_focus(ListFocus::Main);
        assert!(list.step_pane(true, [1, 0, 2]));
        assert_eq!(list.pane(), NominatorsPane::Targets);
        assert!(list.move_in_pane(false, 2));
        assert_eq!(list.targets_state.selected(), Some(1));
        assert!(list.step_pane(true, [1, 0, 2]));
        assert_eq!(list.pane(), NominatorsPane::Nominators);
        assert!(!list.move_in_pane(true, 1));
        // Backwards it leaves the lists from the nominators
        assert!(!list.step_pane(false, [1, 0, 2]));

        list.step_pane(true, [1, 2, 2]);
        list.set_focus(ListFocus::Compact);
        assert_eq!(list.pane(), NominatorsPane::Nominators);
    }

    #[test]
    fn left_and_right_switch_between_the_candidates_and_the_targets() {
        let mut list = NominatorsList::default();
        list.set_focus(ListFocus::Main);
        // The nominators keep left and right for the windows
        assert!(!list.switch_pane([1, 3, 2]));

        list.step_pane(true, [1, 3, 2]);
        list.move_in_pane(true, 3);
        assert!(list.switch_pane([1, 3, 2]));
        assert_eq!(list.pane(), NominatorsPane::Targets);
        assert!(list.switch_pane([1, 3, 2]));
        assert_eq!(list.pane(), NominatorsPane::Candidates);
        assert_eq!(list.candidates_state.selected(), Some(1));

        // Nothing to switch to
        assert!(list.switch_pane([1, 3, 0]));
        assert_eq!(list.pane(), NominatorsPane::Candidates);
    }

    #[test]
    fn the_draft_changes_the_targets_until_they_match_the_chain_again() {
        let runtime = SupportedRuntime::AssetHubPolkadot;
        let mut list = NominatorsList::default();
        list.add(Nominator::new(runtime, AccountId32::from([9; 32])));
        list.table_state.select(Some(0));
        let key = list.get_selected().unwrap().key().clone();

        assert!(list.toggle_target([1; 32], Some(16)));
        assert!(list.has_draft(&key));
        assert!(list.toggle_target([1; 32], Some(16)));
        assert!(!list.has_draft(&key));

        for id in 0..16 {
            assert!(list.toggle_target([id as u8; 32], Some(16)));
        }
        assert!(!list.toggle_target([200; 32], Some(16)));
        list.reset_draft(&key);
        assert!(!list.has_draft(&key));
    }
}
