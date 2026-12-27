//! Editing a list of mouse bindings of `bar.toml` in place: an entry whose
//! binding stands is not touched, so what the user wrote around it stays,
//! and an entry the bar leaves out is not touched either.

use toml_edit::{ArrayOfTables, InlineTable, Item, Table, TableLike, Value, value};

use super::{SettingsDocument, tables_for};
use crate::Result;
use crate::config::bar_mouse_binding::Binding;

/// What an edit does to the entries of a list, by their place in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Change<B> {
    /// The entry at this place takes these values.
    Set(usize, B),
    /// The entries at these places go.
    Remove(Vec<usize>),
    /// A new entry goes at the end.
    Append(B),
}

/// What changes in `entries`, as the file lists them, for the bindings in
/// effect to be `rows`.
///
/// A binding whose row is what stands already is left alone, whatever
/// else the entries for it are. For one that differs, the last entry the
/// bar takes for it is changed, or one is added when it has none, and a
/// binding that goes back to its default has its entries removed. An entry
/// the bar leaves out is never part of it.
pub(super) fn plan<B: Binding>(entries: &[B], rows: &[B]) -> Vec<Change<B>> {
    let standing = B::effective(entries);
    let defaults = B::defaults();
    let mut keys: Vec<(Option<&str>, Option<&str>)> = Vec::new();
    for key in rows.iter().chain(&standing).map(B::key) {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    let mut changes = Vec::new();
    for key in keys {
        let now = standing.iter().find(|r| r.key() == key);
        let wanted = rows.iter().rev().find(|r| r.key() == key);
        if now == wanted {
            continue;
        }
        let default = defaults.iter().find(|d| d.key() == key);
        let entry = match (wanted, default) {
            (Some(row), Some(default)) if row == default => None,
            (Some(row), _) => Some(row.clone()),
            (None, Some(default)) => Some(default.removing()),
            (None, None) => None,
        };
        let places: Vec<usize> = (0..entries.len())
            .filter(|&at| entries[at].taken() && entries[at].key() == key)
            .collect();
        match (entry, places.last()) {
            (None, _) if places.is_empty() => {}
            (None, _) => changes.push(Change::Remove(places)),
            (Some(entry), Some(&at)) => changes.push(Change::Set(at, entry)),
            (Some(entry), None) => changes.push(Change::Append(entry)),
        }
    }
    changes
}

impl SettingsDocument {
    /// Makes the list of `B` give `rows`, changing only what differs. The
    /// file is left as it was when it already does.
    pub(super) fn edit_list<B: Binding>(&mut self, rows: &[B]) -> Result<()> {
        self.bar_config()?;
        let entries: Vec<B> = self
            .doc
            .get("mouse")
            .and_then(Item::as_table_like)
            .and_then(|mouse| mouse.get(B::LIST))
            .map(|list| tables(list).into_iter().map(read).collect())
            .unwrap_or_default();
        let changes = plan(&entries, rows);
        if changes.is_empty() {
            return Ok(());
        }
        let Some(mouse) = tables_for(self.doc.as_table_mut(), &["mouse"]) else {
            return Err(self.error("mouse has no table to go in"));
        };
        apply(mouse, B::LIST, B::KEYS, changes);
        self.dirty = true;
        Ok(())
    }
}

/// The entries of `list`, whether it is an array of tables or an array of
/// inline tables.
fn tables(list: &Item) -> Vec<&dyn TableLike> {
    match list {
        Item::ArrayOfTables(list) => list.iter().map(|t| t as &dyn TableLike).collect(),
        Item::Value(Value::Array(list)) => list
            .iter()
            .filter_map(|v| v.as_inline_table().map(|t| t as &dyn TableLike))
            .collect(),
        _ => Vec::new(),
    }
}

fn tables_mut(list: &mut Item) -> Vec<&mut dyn TableLike> {
    match list {
        Item::ArrayOfTables(list) => list.iter_mut().map(|t| t as &mut dyn TableLike).collect(),
        Item::Value(Value::Array(list)) => list
            .iter_mut()
            .filter_map(|v| v.as_inline_table_mut().map(|t| t as &mut dyn TableLike))
            .collect(),
        _ => Vec::new(),
    }
}

/// The entry `table` is, with `None` for a key it leaves out or whose
/// value is not text.
fn read<B: Binding>(table: &dyn TableLike) -> B {
    B::from_parts(B::KEYS.map(|key| table.get(key)?.as_str().map(str::to_string)))
}

fn apply<B: Binding>(
    mouse: &mut dyn TableLike,
    name: &str,
    keys: [&str; 3],
    changes: Vec<Change<B>>,
) {
    let empty = mouse.get(name).is_none_or(|list| tables(list).is_empty());
    if empty {
        mouse.remove(name);
        mouse.insert(name, Item::ArrayOfTables(ArrayOfTables::new()));
    }
    let Some(list) = mouse.get_mut(name) else {
        return;
    };
    let mut places = Vec::new();
    let mut appended = Vec::new();
    for change in changes {
        match change {
            Change::Set(at, entry) => {
                if let Some(table) = tables_mut(list).into_iter().nth(at) {
                    set(table, keys, &entry);
                }
            }
            Change::Remove(at) => places.extend(at),
            Change::Append(entry) => appended.push(entry),
        }
    }
    places.sort_unstable();
    for at in places.iter().rev() {
        remove(list, *at);
    }
    for entry in &appended {
        push(list, keys, entry);
    }
    let gone = !places.is_empty() && tables(list).is_empty();
    if gone {
        mouse.remove(name);
    }
}

/// Gives `table` the values of `entry`, changing only those that differ
/// and keeping the comments around them.
fn set<B: Binding>(table: &mut dyn TableLike, keys: [&str; 3], entry: &B) {
    for (key, text) in keys.into_iter().zip(entry.parts()) {
        let Some(text) = text else { continue };
        match table.get_mut(key) {
            Some(Item::Value(old)) if old.as_str() == Some(text) => {}
            Some(Item::Value(old)) => {
                let mut new = Value::from(text);
                *new.decor_mut() = old.decor().clone();
                *old = new;
            }
            _ => {
                table.insert(key, value(text));
            }
        }
    }
}

fn remove(list: &mut Item, at: usize) {
    match list {
        Item::ArrayOfTables(list) => {
            list.remove(at);
        }
        Item::Value(Value::Array(list)) => {
            list.remove(at);
        }
        _ => {}
    }
}

fn push<B: Binding>(list: &mut Item, keys: [&str; 3], entry: &B) {
    match list {
        Item::ArrayOfTables(list) => {
            let mut table = Table::new();
            set(&mut table, keys, entry);
            list.push(table);
        }
        Item::Value(Value::Array(list)) => {
            let mut table = InlineTable::new();
            set(&mut table, keys, entry);
            list.push(table);
        }
        _ => {}
    }
}
