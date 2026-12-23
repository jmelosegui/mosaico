//! What the click and the wheel lists of `bar.toml` have in common: an
//! entry names a widget, a second key (the button or the direction) and an
//! action, and the bindings in effect are the defaults with the entries
//! the bar takes over them.

use crate::bar::{WidgetClicks, WidgetWheel};

use super::{ClickBinding, WheelBinding};

/// An entry of `[[mouse.click]]` or `[[mouse.wheel]]`.
pub(crate) trait Binding: Clone + PartialEq + Sized {
    /// The key of the list in the `[mouse]` table.
    const LIST: &'static str;
    /// The keys of an entry: the widget, the button or direction, the
    /// action.
    const KEYS: [&'static str; 3];
    /// The action that removes a binding.
    const NONE: &'static str;

    /// The values of the keys of the entry, `None` for one it leaves out.
    fn parts(&self) -> [Option<&str>; 3];

    /// The entry with these values.
    fn from_parts(parts: [Option<String>; 3]) -> Self;

    /// The bindings a bar has before any entry changes them.
    fn defaults() -> Vec<Self>;

    /// Whether the bar takes the entry, or leaves it out.
    fn taken(&self) -> bool;

    /// What the entry binds: its widget and button or direction.
    fn key(&self) -> (Option<&str>, Option<&str>) {
        let [widget, second, _] = self.parts();
        (widget, second)
    }

    /// The bindings in effect with `entries` over the defaults: the
    /// entries in order, each replacing the binding of its widget and
    /// button or direction, adding one, or with the `none` action removing
    /// it. An entry the bar leaves out is skipped, as the bar skips it.
    fn effective(entries: &[Self]) -> Vec<Self> {
        let mut rows = Self::defaults();
        for entry in entries.iter().filter(|entry| entry.taken()) {
            let at = rows.iter().position(|row| row.key() == entry.key());
            let removes = entry.parts()[2] == Some(Self::NONE);
            match (at, removes) {
                (Some(at), true) => {
                    rows.remove(at);
                }
                (Some(at), false) => rows[at] = entry.clone(),
                (None, false) => rows.push(entry.clone()),
                (None, true) => {}
            }
        }
        rows
    }

    /// The entries that give exactly the bindings in `rows`: those that are
    /// not a default, and a `none` entry for each default `rows` has no
    /// binding of its widget and button or direction to replace. Of two
    /// rows for one binding the later counts. Empty for the defaults.
    fn entries_for(rows: &[Self]) -> Vec<Self> {
        let mut kept: Vec<&Self> = Vec::new();
        for row in rows {
            kept.retain(|k| k.key() != row.key());
            kept.push(row);
        }
        let defaults = Self::defaults();
        let mut entries: Vec<Self> = defaults
            .iter()
            .filter(|d| !kept.iter().any(|k| k.key() == d.key()))
            .map(Self::removing)
            .collect();
        entries.extend(kept.into_iter().filter(|k| !defaults.contains(k)).cloned());
        entries
    }

    /// The entry that removes the binding of this one.
    fn removing(&self) -> Self {
        let [widget, second, _] = self.parts();
        Self::from_parts([
            widget.map(str::to_string),
            second.map(str::to_string),
            Some(Self::NONE.to_string()),
        ])
    }
}

impl Binding for ClickBinding {
    const LIST: &'static str = "click";
    const KEYS: [&'static str; 3] = ["widget", "button", "action"];
    const NONE: &'static str = ClickBinding::NONE;

    fn parts(&self) -> [Option<&str>; 3] {
        [
            self.widget.as_deref(),
            self.button.as_deref(),
            self.action.as_deref(),
        ]
    }

    fn from_parts([widget, button, action]: [Option<String>; 3]) -> Self {
        Self {
            widget,
            button,
            action,
        }
    }

    fn defaults() -> Vec<Self> {
        ClickBinding::defaults()
    }

    fn taken(&self) -> bool {
        WidgetClicks::takes(self)
    }
}

impl Binding for WheelBinding {
    const LIST: &'static str = "wheel";
    const KEYS: [&'static str; 3] = ["widget", "direction", "action"];
    const NONE: &'static str = WheelBinding::NONE;

    fn parts(&self) -> [Option<&str>; 3] {
        [
            self.widget.as_deref(),
            self.direction.as_deref(),
            self.action.as_deref(),
        ]
    }

    fn from_parts([widget, direction, action]: [Option<String>; 3]) -> Self {
        Self {
            widget,
            direction,
            action,
        }
    }

    fn defaults() -> Vec<Self> {
        WheelBinding::defaults()
    }

    fn taken(&self) -> bool {
        WidgetWheel::takes(self)
    }
}
