//! The Keybindings page: the hotkeys of `keybindings.toml`, in two tabs.
//! Actions holds the actions of mosaico, each on the keys that trigger
//! it; Applications holds the programs keys start.

mod app_editor;
mod apps;
mod banner;
mod capture;
mod edits;
mod header;
pub(super) mod labels;
mod load;
mod row;
mod rows;
mod unbound;

use eframe::egui::Ui;
use mosaico_core::Action;
use mosaico_core::config::{
    ConfigStore, Keybinding, KeybindingsDocument, LaunchBinding, Modifier, keybinding,
};

use self::app_editor::Editor;
use self::banner::Choice;
use self::load::launches_of;
use super::{FilePage, Page};
use crate::theme::Colors;
use crate::widgets;

/// The tabs, in order.
const TABS: [&str; 2] = ["Actions", "Applications"];
const APPS: usize = 1;

/// A row of the page: a keybinding or a launch binding, by its position
/// among its kind in the file, or an action the file has no binding for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Row {
    Action(usize),
    Launch(usize),
    /// An action on no key, with no entry in the file until it is given
    /// one.
    Unbound(Action),
}

/// A launch binding as the file holds it, or why it cannot be read.
type Launch = Result<LaunchBinding, String>;

/// A shortcut pressed that another binding already has.
struct Pending {
    key: String,
    modifiers: Vec<Modifier>,
    /// The bindings that have it.
    others: Vec<Row>,
    /// The shortcut as the banner says it: `Alt Shift H`.
    shortcut: String,
    /// What the other bindings do.
    owners: String,
}

/// The Keybindings page, editing `keybindings.toml`.
pub struct KeybindingsPage {
    store: ConfigStore,
    /// The file open for editing, unless it cannot be.
    doc: Option<KeybindingsDocument>,
    problem: Option<String>,
    /// The bindings as the file holds them.
    saved: Vec<Keybinding>,
    /// The bindings with the edits made so far.
    current: Vec<Keybinding>,
    /// The actions a key can run that `current` has no binding for, shown
    /// on no key.
    unbound: Vec<Action>,
    /// For each binding, what else its combination is bound to.
    clashes: Vec<Option<String>>,
    /// The launch bindings as the file holds them.
    saved_launches: Vec<Launch>,
    /// The launch bindings with the edits made so far.
    launches: Vec<Launch>,
    /// For each launch binding, what else its combination is bound to.
    launch_clashes: Vec<Option<String>>,
    /// The launch binding whose editor is open.
    editing: Option<Editor>,
    defaults: Vec<Keybinding>,
    /// The row waiting for a key press.
    capturing: Option<Row>,
    /// Why the last key press was not taken.
    refused: Option<String>,
    /// A shortcut pressed that is bound already, waiting for the user to
    /// replace it or cancel.
    pending: Option<Pending>,
    /// What the filter field holds.
    filter: String,
    /// The tab shown, an index into `TABS`.
    tab: usize,
}

impl KeybindingsPage {
    /// The page for the file of `store`.
    pub fn new(store: ConfigStore) -> Self {
        let mut page = Self {
            store,
            doc: None,
            problem: None,
            saved: Vec::new(),
            current: Vec::new(),
            unbound: Vec::new(),
            clashes: Vec::new(),
            saved_launches: Vec::new(),
            launches: Vec::new(),
            launch_clashes: Vec::new(),
            editing: None,
            defaults: keybinding::defaults(),
            capturing: None,
            refused: None,
            pending: None,
            filter: String::new(),
            tab: 0,
        };
        page.load();
        page
    }
}

/// The combination of `binding` as `Alt+Shift+J`, nothing when it has no
/// key, or what the file says when its key is not one.
fn combo_text(binding: &Keybinding) -> String {
    match binding.combo() {
        Ok(Some(combo)) => combo.to_string(),
        Ok(None) => String::new(),
        Err(_) => {
            let key = binding.key.as_deref().unwrap_or_default();
            format!("{key} (unknown key)")
        }
    }
}

impl FilePage for KeybindingsPage {
    fn page(&self) -> Page {
        Page::Keybindings
    }

    fn changes(&self) -> usize {
        let moved = (self.current.iter())
            .filter(|now| {
                let was = self.saved_of(now.action).map(combo_text);
                was.is_none_or(|was| was != combo_text(now))
            })
            .count();
        let dropped = (self.saved.iter())
            .filter(|was| !self.current.iter().any(|now| now.action == was.action))
            .count();
        moved + dropped + self.launch_changes()
    }

    fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    fn matches(&self, query: &str) -> usize {
        let actions = (0..self.current.len()).filter(|&i| self.row_matches(i, query));
        actions.count() + self.unbound_matching(query) + self.apps_matching(query)
    }

    fn show(&mut self, ui: &mut Ui, c: &Colors, query: &str) {
        // A search of the window shows both tabs, and replaces the filter.
        let searching = !query.trim().is_empty();
        if !searching {
            widgets::tabs(ui, c, &TABS, &mut self.tab);
        }
        let apps = self.tab == APPS;
        let shown = |row| searching || matches!(row, Row::Launch(_)) == apps;
        // Only the tab showing the row waiting for a key takes the press.
        if self.capturing.is_some_and(shown) {
            self.take_key_press(ui);
        }
        let mut chosen = Choice::Undecided;
        let mut clicked = None;
        if searching || !apps {
            clicked = self.show_actions(ui, c, query, &mut chosen);
        }
        if searching || apps {
            clicked = clicked.or(self.show_apps(ui, c, query, &mut chosen));
        }
        match chosen {
            Choice::Undecided => {}
            Choice::Cancel => self.stop_capture(),
            Choice::Replace => self.replace(),
        }
        if let Some((row, click)) = clicked {
            self.click(row, click);
        }
    }

    fn apply(&mut self) -> Result<(), String> {
        let Some(doc) = &mut self.doc else {
            return Err(self.problem.clone().unwrap_or_default());
        };
        let clashes = doc.conflicts();
        if !clashes.is_empty() {
            let names: Vec<_> = clashes.iter().map(|c| c.combo.to_string()).collect();
            return Err(format!(
                "keybindings are bound twice: {}. Give one of each a different key",
                names.join(", ")
            ));
        }
        doc.save().map_err(|e| e.to_string())?;
        self.saved = doc.bindings();
        self.saved_launches = launches_of(doc);
        Ok(())
    }

    fn revert(&mut self) {
        self.stop_capture();
        self.editing = None;
        self.load();
    }

    /// Follows the file while nothing is edited. An open editor stays
    /// open, and starts over from the file when it changed under it.
    fn reload(&mut self) {
        self.load();
        if let Some(editor) = &self.editing
            && let Some(Ok(launch)) = self.launches.get(editor.index)
            && editor.applied_to(launch) != *launch
        {
            self.editing = Some(Editor::of(editor.index, launch));
        }
    }
}
