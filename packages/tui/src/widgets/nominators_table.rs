use crate::widgets::input_filter::InputInlineFilterWidget;
use crate::widgets::nominators_targets::Sign;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Modifier, Style, Styled},
    text::{Line, Span, Text},
    widgets::{Block, Cell, Padding, Row, StatefulWidget, Table, TableState, Widget},
};
use suno_config::SupportedRuntime;
use suno_primitives::Validator;
use suno_theme::Theme;

/// What the last column of the lists shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LastColumn {
    #[default]
    Commission,
    OwnStake,
}

impl LastColumn {
    pub fn of(runtime: SupportedRuntime) -> Self {
        match runtime.relay_chain() {
            SupportedRuntime::Polkadot => Self::OwnStake,
            _ => Self::Commission,
        }
    }

    fn header(self) -> &'static str {
        match self {
            Self::Commission => "commission",
            Self::OwnStake => "own-stake",
        }
    }

    fn width(self) -> u16 {
        match self {
            Self::Commission => 10,
            Self::OwnStake => 14,
        }
    }

    fn value(self, validator: &Validator) -> String {
        match self {
            Self::Commission => validator.prefs_next.commission_as_percentage(2),
            // Empty until the ledger is loaded
            Self::OwnStake if validator.bounded() == 0 => String::new(),
            Self::OwnStake => validator.bounded_extended(4).1,
        }
    }
}

/// The row of a validator: a candidate, or a target when it has a `sign`.
pub fn validator_row(
    theme: Theme,
    validator: &Validator,
    sign: Option<Sign>,
    column: LastColumn,
) -> Row<'static> {
    // The preferences the nominations would apply to, the ones of the next era
    let prefs = &validator.prefs_next;
    // A target shows what the draft does to it, and a candidate where it is listed from,
    // unless it was only found on-chain, as most are. Being blocked comes before the origin
    let symbol = match sign.and_then(Sign::symbol) {
        Some(symbol) => symbol,
        None if prefs.blocked => prefs.blocked_symbol(),
        None if sign.is_none() && validator.is_tracked() => validator.origins.symbol(),
        None => "",
    };
    // A removed target is crossed out, apart from its sign
    let is_removed = sign == Some(Sign::Remove);
    let text = |content: String| {
        let style = if is_removed {
            Style::default().add_modifier(Modifier::CROSSED_OUT)
        } else {
            Style::default()
        };
        Line::from(Span::styled(content, style))
    };
    let row = Row::new(vec![
        Cell::from(Text::from(symbol).style(theme.paragraph.label(false))),
        Cell::from(text(validator.status().to_string())),
        Cell::from(text(validator.display_identity())),
        Cell::from(text(column.value(validator)).alignment(Alignment::Right)),
    ]);
    if is_removed || validator.is_waiting() || prefs.blocked {
        row.style(Style::default().add_modifier(Modifier::DIM))
    } else {
        row
    }
}

/// A list of validators with its title and, when given, its filter and a note at the bottom.
#[allow(clippy::too_many_arguments)]
pub fn render_list(
    theme: Theme,
    title: Vec<Span<'static>>,
    note: Option<Span<'static>>,
    filter: Option<InputInlineFilterWidget>,
    rows: Vec<Row<'static>>,
    is_selected: bool,
    area: Rect,
    buf: &mut Buffer,
    is_odd: bool,
    column: LastColumn,
    table_state: &mut TableState,
) {
    let block = Block::default()
        .style(theme.block.alt(is_odd))
        .padding(Padding::proportional(1));
    let content_area = block.inner(area);
    block.render(area, buf);

    // The filter takes a margin line and its input, and leaves a line below
    let heights = if filter.is_some() {
        [1, 2, 1]
    } else {
        [2, 0, 0]
    };
    // The note takes its line, and leaves a line above
    let note_height = if note.is_some() { 1 } else { 0 };
    let [title_area, filter_area, _, body_area, _, note_area] = Layout::vertical([
        Constraint::Length(heights[0]),
        Constraint::Length(heights[1]),
        Constraint::Length(heights[2]),
        Constraint::Fill(1),
        Constraint::Length(note_height),
        Constraint::Length(note_height),
    ])
    .areas(content_area);

    Line::from(title).render(title_area, buf);
    if let Some(filter) = filter {
        filter.render(filter_area, buf);
    }
    if let Some(note) = note {
        Line::from(note.style(theme.paragraph.label_italic)).render(note_area, buf);
    }

    let header = Row::new(vec![
        Cell::from(""),
        Cell::from(Text::from("◈").alignment(Alignment::Center)),
        Cell::from("identity"),
        Cell::from(Text::from(column.header()).alignment(Alignment::Right)),
    ]);
    let widths = [
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(column.width()),
    ];

    // The rows may be fewer than when the selection was made
    if let Some(selected) = table_state.selected() {
        table_state.select(Some(selected.min(rows.len().saturating_sub(1))));
    }

    let table = Table::new(rows, widths)
        .header(header.set_style(theme.table.header))
        .row_highlight_style(theme.table.row_highlight(is_selected));
    // The selection is only shown on the list it is on, which keeps its position
    let mut hidden = TableState::default().with_offset(table_state.offset());
    let state = if is_selected {
        table_state
    } else {
        &mut hidden
    };
    StatefulWidget::render(table, body_area, buf, state);
}
