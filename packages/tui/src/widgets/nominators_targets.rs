use crate::widgets::nominators::{NominatorsList, NominatorsPane};
use crate::widgets::nominators_table::{render_list, validator_row, LastColumn};
use crate::widgets::validators::ValidatorsList;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::Span,
    widgets::{Cell, Row, StatefulWidget},
};
use suno_primitives::{
    key::{AccountBytes, AccountKey},
    Nominator,
};
use suno_theme::Theme;

/// The targets of the nominator selected, listed under the nominators on the right, with the
/// changes drafted. `tab` moves the selection to them, and `space` removes or restores one.
#[derive(Debug)]
pub struct NominatorsTargetsWidget<'a> {
    validators: &'a ValidatorsList,
    theme: Theme,
    /// The number of validators the nominator can target, shown once known
    max_targets: Option<u32>,
}

impl<'a> NominatorsTargetsWidget<'a> {
    pub fn new(validators: &'a ValidatorsList, theme: Theme) -> Self {
        Self {
            validators,
            theme,
            max_targets: None,
        }
    }

    pub fn with_max_targets(mut self, max_targets: Option<u32>) -> Self {
        self.max_targets = max_targets;
        self
    }
}

impl StatefulWidget for NominatorsTargetsWidget<'_> {
    type State = NominatorsList;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let mut title = vec![Span::raw("Targets").style(self.theme.paragraph.label)];
        let mut rows: Vec<Row> = Vec::new();
        let mut column = LastColumn::default();
        let mut note = None;
        if let Some(nominator) = state.get_selected() {
            column = LastColumn::of(nominator.runtime());
            let draft = state.draft_targets(nominator);
            let targets = target_rows(nominator, draft);
            title.push(Span::raw(match self.max_targets {
                Some(max) => format!(" {}/{max}", draft.len()),
                None => format!(" {}", draft.len()),
            }));
            let changes = targets.iter().filter(|(_, s)| *s != Sign::Keep).count();
            if changes > 0 {
                let noun = if changes == 1 { "change" } else { "changes" };
                note = Some(Span::raw(format!("{changes} {noun} not submitted")));
            }

            // The targets are listed, whether or not the validator is loaded
            rows = targets
                .iter()
                .map(
                    |(key, sign)| match self.validators.get_validator_by_key(key) {
                        Some(validator) => {
                            validator_row(self.theme, validator, Some(*sign), column)
                        }
                        None => Row::new(vec![
                            Cell::from(sign.symbol().unwrap_or_default()),
                            Cell::from(""),
                            Cell::from(key.to_string()),
                        ]),
                    },
                )
                .collect();
        }

        let is_selected = state.focus().is_highlighted() && state.pane() == NominatorsPane::Targets;
        render_list(
            self.theme,
            title,
            note,
            None,
            rows,
            is_selected,
            area,
            buf,
            true,
            column,
            &mut state.targets_state,
        );
    }
}

/// What the draft does to a target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    Keep,
    Add,
    Remove,
}

impl Sign {
    pub fn symbol(self) -> Option<&'static str> {
        match self {
            Self::Keep => None,
            Self::Add => Some("+"),
            Self::Remove => Some("-"),
        }
    }
}

/// The rows of the targets: the ones on-chain, then the ones added by the `draft`. The validators
/// are listed under the relay chain.
pub fn target_rows(nominator: &Nominator, draft: &[AccountBytes]) -> Vec<(AccountKey, Sign)> {
    let relay = nominator.runtime().relay_chain();
    let targets = nominator.targets();
    let on_chain = targets.iter().map(|bytes| {
        let sign = if draft.contains(bytes) {
            Sign::Keep
        } else {
            Sign::Remove
        };
        (AccountKey::from_bytes(relay, *bytes), sign)
    });
    let added = draft
        .iter()
        .filter(|bytes| !targets.contains(bytes))
        .map(|bytes| (AccountKey::from_bytes(relay, *bytes), Sign::Add));
    on_chain.chain(added).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use subxt::utils::AccountId32;
    use suno_config::SupportedRuntime;
    use suno_primitives::staking::Nominations;

    #[test]
    fn the_targets_on_chain_are_listed_before_the_ones_added() {
        let mut nominator =
            Nominator::new(SupportedRuntime::AssetHubKusama, AccountId32::from([9; 32]));
        nominator.set_nominations(Some(Nominations {
            targets: vec![[1; 32]],
            ..Default::default()
        }));

        // Target 1 removed, and 2 added
        let signs: Vec<_> = target_rows(&nominator, &[[2; 32]])
            .into_iter()
            .map(|(_, sign)| sign)
            .collect();
        assert_eq!(signs, vec![Sign::Remove, Sign::Add]);
    }
}
