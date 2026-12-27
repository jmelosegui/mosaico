//! The rows of actions the file has no binding for: on no key, until one
//! is given and the file gets an entry for the action.

use eframe::egui::Ui;
use mosaico_core::Action;

use super::row::{self, Click, RowView};
use super::{KeybindingsPage, Row, combo_text, labels};
use crate::theme::Colors;

/// Whether the row of `action`, on the keys `combo`, matches `query`: its
/// label, its name in the file or its keys hold the text, whatever the
/// case.
pub(super) fn text_matches(action: Action, combo: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    let texts = [labels::label(action), action.to_string(), combo.to_owned()];
    texts.iter().any(|t| t.to_lowercase().contains(&query))
}

impl KeybindingsPage {
    /// How many unbound actions match `query`.
    pub(super) fn unbound_matching(&self, query: &str) -> usize {
        let matching = self.unbound.iter();
        matching.filter(|&&a| text_matches(a, "", query)).count()
    }

    /// Draws the row of an action on no key, and reports what was clicked.
    /// What it asks of the user is the same as a bound row left on no key.
    pub(super) fn show_unbound(&self, ui: &mut Ui, c: &Colors, action: Action) -> Click {
        let row = Row::Unbound(action);
        let combo = match &self.pending {
            Some(p) if self.capturing == Some(row) => p.shortcut.replace(' ', "+"),
            _ => String::new(),
        };
        let keys: Vec<String> = (combo.split('+'))
            .filter(|k| !k.is_empty())
            .map(str::to_owned)
            .collect();
        let default = self.default_of(action).map(combo_text);
        let label = labels::label(action);
        let id = action.to_string();
        let view = RowView {
            label: &label,
            id: &id,
            keys: &keys,
            unsaved: false,
            default: default.as_deref(),
            clash: None,
            capturing: self.prompt(row),
            app: None,
        };
        row::draw(ui, c, &view)
    }
}
