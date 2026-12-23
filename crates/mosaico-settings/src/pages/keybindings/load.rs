//! Reading the open file into the page: the bindings, their clashes and
//! the actions with no binding.

use mosaico_core::Action;
use mosaico_core::config::{Keybinding, KeybindingsDocument};

use super::{KeybindingsPage, Launch, Row, apps, labels};

impl KeybindingsPage {
    pub(super) fn load(&mut self) {
        match self.store.open_keybindings() {
            Ok(doc) => {
                self.saved = doc.bindings();
                self.saved_launches = launches_of(&doc);
                self.doc = Some(doc);
                self.problem = None;
            }
            Err(e) => {
                self.doc = None;
                self.saved.clear();
                self.saved_launches.clear();
                self.problem = Some(e.to_string());
            }
        }
        self.refresh();
    }

    /// Reads the bindings and their clashes from the open file.
    pub(super) fn refresh(&mut self) {
        let Some(doc) = &self.doc else {
            self.current.clear();
            self.unbound.clear();
            self.clashes.clear();
            self.launches.clear();
            self.launch_clashes.clear();
            self.capturing = None;
            self.editing = None;
            return;
        };
        self.current = doc.bindings();
        self.unbound = unbound_actions(&self.current);
        self.launches = launches_of(doc);
        self.clashes = vec![None; self.current.len()];
        self.launch_clashes = vec![None; self.launches.len()];
        for conflict in doc.conflicts() {
            let rows = (conflict.bindings.iter().map(|&i| Row::Action(i)))
                .chain(conflict.launches.iter().map(|&i| Row::Launch(i)));
            let rows: Vec<Row> = rows.collect();
            for &row in &rows {
                let others: Vec<_> = (rows.iter().filter(|&&o| o != row))
                    .map(|&o| self.owner(o))
                    .collect();
                let clash = Some(format!("Also bound to {}.", others.join(", ")));
                match row {
                    Row::Action(i) => self.clashes[i] = clash,
                    Row::Launch(i) => self.launch_clashes[i] = clash,
                    Row::Unbound(_) => {}
                }
            }
        }
        let gone = |row| match row {
            Row::Action(i) => i >= self.current.len(),
            Row::Launch(i) => i >= self.launches.len(),
            Row::Unbound(action) => !self.unbound.contains(&action),
        };
        if self.capturing.is_some_and(gone) {
            self.capturing = None;
        }
        if self
            .editing
            .as_ref()
            .is_some_and(|e| e.index >= self.launches.len())
        {
            self.editing = None;
        }
    }

    /// What the binding of `row` does, as a clash names it.
    pub(super) fn owner(&self, row: Row) -> String {
        match row {
            Row::Action(i) => self.current.get(i).map(|b| labels::label(b.action)),
            Row::Unbound(action) => Some(labels::label(action)),
            Row::Launch(i) => match self.launches.get(i) {
                Some(Ok(launch)) => Some(apps::label(launch)),
                _ => Some(format!("launch binding {}", i + 1)),
            },
        }
        .unwrap_or_default()
    }
}

pub(super) fn launches_of(doc: &KeybindingsDocument) -> Vec<Launch> {
    let launches = doc.launches().into_iter();
    launches.map(|l| l.map_err(|e| e.to_string())).collect()
}

/// The actions a key can run that none of `bindings` is on, in the order
/// of [`Action::all`].
fn unbound_actions(bindings: &[Keybinding]) -> Vec<Action> {
    let all = Action::all().into_iter();
    all.filter(|a| !bindings.iter().any(|b| b.action == *a))
        .collect()
}
