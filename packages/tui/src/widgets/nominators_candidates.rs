use crate::widgets::input_filter::matches_query;
use crate::widgets::nominators::{NominatorsList, NominatorsPane};
use crate::widgets::nominators_table::{render_list, validator_row, LastColumn};
use crate::widgets::validators::ValidatorsList;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::Span,
    widgets::{Row, StatefulWidget},
};
use suno_config::CONFIG;
use suno_primitives::{key::AccountBytes, Nominator, Validator};
use suno_theme::Theme;

/// The validators the nominator selected could nominate, listed under the nominators on the
/// left. `tab` moves the selection to them, typing filters them, and `space` adds one to the
/// targets.
#[derive(Debug)]
pub struct NominatorsCandidatesWidget<'a> {
    validators: &'a ValidatorsList,
    theme: Theme,
    /// Whether the filter is shown above the list
    with_filter: bool,
}

impl<'a> NominatorsCandidatesWidget<'a> {
    pub fn new(validators: &'a ValidatorsList, theme: Theme) -> Self {
        Self {
            validators,
            theme,
            with_filter: false,
        }
    }

    pub fn with_filter(mut self, with_filter: bool) -> Self {
        self.with_filter = with_filter;
        self
    }
}

impl StatefulWidget for NominatorsCandidatesWidget<'_> {
    type State = NominatorsList;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let mut title = vec![Span::raw("Candidates").style(self.theme.paragraph.label)];
        let mut rows: Vec<Row> = Vec::new();
        let mut column = LastColumn::default();
        let mut note = None;
        if let Some(nominator) = state.get_selected() {
            column = LastColumn::of(nominator.runtime());
            let draft = state.draft_targets(nominator);
            rows = candidates(nominator, draft, self.validators, state.query())
                .into_iter()
                .map(|v| validator_row(self.theme, v, None, column))
                .collect();

            title.push(Span::raw(format!(" {}", rows.len())));
            if !CONFIG.features().all_validators_visible() {
                note = Some(Span::raw("ctrl+o to switch on show_all_validators"));
            }
        }

        let filter = self
            .with_filter
            .then(|| state.filter().as_inline_filter(self.theme, rows.len()));
        // Without the title, the header, the padding, the filter and the note
        let filter_height = if filter.is_some() { 2 } else { 0 };
        let note_height = if note.is_some() { 2 } else { 0 };
        state.candidates_height = area.height.saturating_sub(5 + filter_height + note_height);

        let is_selected =
            state.focus().is_highlighted() && state.pane() == NominatorsPane::Candidates;
        render_list(
            self.theme,
            title,
            note,
            filter,
            rows,
            is_selected,
            area,
            buf,
            false,
            column,
            &mut state.candidates_state,
        );
    }
}

/// The validators listed on the chain of the nominator that are not on the targets rows and
/// match the `query`.
pub fn candidates<'a>(
    nominator: &Nominator,
    draft: &[AccountBytes],
    validators: &'a ValidatorsList,
    query: &str,
) -> Vec<&'a Validator> {
    let relay = nominator.runtime().relay_chain();
    let targets = nominator.targets();
    validators
        .validators_iter()
        .filter(|v| {
            let bytes = &v.key().bytes;
            v.runtime() == relay
                && !targets.contains(bytes)
                && !draft.contains(bytes)
                && (query.is_empty()
                    || matches_query(query, &[&v.display_identity(), v.account.address()]))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use subxt::utils::AccountId32;
    use suno_config::SupportedRuntime;
    use suno_primitives::{origin::Origin, staking::Nominations};

    fn validator(id: u8, runtime: SupportedRuntime) -> Validator {
        Validator::with_origin(runtime, AccountId32::from([id; 32]), Origin::Pinned)
    }

    #[test]
    fn candidates_are_the_validators_of_the_chain_not_on_the_targets() {
        let mut validators = ValidatorsList::default();
        validators.add_validator(validator(1, SupportedRuntime::Kusama));
        validators.add_validator(validator(2, SupportedRuntime::Kusama));
        validators.add_validator(validator(3, SupportedRuntime::Kusama));
        validators.add_validator(validator(4, SupportedRuntime::Polkadot));

        let mut nominator =
            Nominator::new(SupportedRuntime::AssetHubKusama, AccountId32::from([9; 32]));
        nominator.set_nominations(Some(Nominations {
            targets: vec![[1; 32]],
            ..Default::default()
        }));

        // Target 1 removed, and 2 added, both stay on the targets
        let draft = [[2; 32]];
        let listed: Vec<_> = candidates(&nominator, &draft, &validators, "")
            .iter()
            .map(|v| v.key().bytes)
            .collect();
        assert_eq!(listed, vec![[3; 32]]);
        assert!(candidates(&nominator, &draft, &validators, "nobody").is_empty());
    }
}
