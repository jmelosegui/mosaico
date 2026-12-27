//! The `[[mouse.wheel]]` entries of `bar.toml`: what the wheel runs on a
//! kind of widget.

use serde::{Deserialize, Serialize};

/// An entry of `[[mouse.wheel]]`: the action a turn of the wheel in a
/// direction runs on a kind of widget, as the file writes them, with
/// `None` for a key it leaves out.
///
/// The names are kept as text and checked as the bar takes the config
/// (see [`WidgetWheel`](crate::bar::WidgetWheel)), so an entry with a name
/// the bar does not know is left out on its own, and the rest of the file
/// applies. The entries only count with `scroll = "widgets"`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WheelBinding {
    /// The kind of widget, by its `type`, such as `"layout"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget: Option<String>,
    /// The direction: `"up"` or `"down"`. Up also means left, and down
    /// also means right.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// The action, named as in `keybindings.toml`, such as
    /// `"cycle-layout"`, or [`NONE`](Self::NONE).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

impl WheelBinding {
    /// The `action` that removes the binding of its widget and direction,
    /// a default included.
    pub const NONE: &'static str = "none";

    /// The binding of a turn of the wheel in `direction` over the `widget`
    /// kind to `action`.
    pub fn new(widget: &str, direction: &str, action: &str) -> Self {
        Self {
            widget: Some(widget.to_string()),
            direction: Some(direction.to_string()),
            action: Some(action.to_string()),
        }
    }

    /// The bindings a bar has before `[[mouse.wheel]]` changes any: over
    /// the workspaces widget up goes to the workspace before and down to
    /// the one after, over the media widget up goes back a track and down
    /// skips to the next, and over the layout widget up cycles the layout
    /// backwards and down forwards.
    pub fn defaults() -> Vec<Self> {
        vec![
            Self::new("workspaces", "up", "goto-workspace-prev"),
            Self::new("workspaces", "down", "goto-workspace-next"),
            Self::new("media", "up", "media-previous"),
            Self::new("media", "down", "media-next"),
            Self::new("layout", "up", "cycle-layout-prev"),
            Self::new("layout", "down", "cycle-layout"),
        ]
    }

    /// The bindings in effect with `entries` over the defaults: the
    /// entries in order, each replacing the binding of its widget and
    /// direction, adding one, or with [`NONE`](Self::NONE) removing it. An
    /// entry that leaves out a key is skipped.
    pub fn effective(entries: &[Self]) -> Vec<Self> {
        let mut rows = Self::defaults();
        for entry in entries {
            let (Some(widget), Some(direction), Some(action)) =
                (&entry.widget, &entry.direction, &entry.action)
            else {
                continue;
            };
            let at = rows.iter().position(|r| {
                r.widget.as_ref() == Some(widget) && r.direction.as_ref() == Some(direction)
            });
            match (at, action == Self::NONE) {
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

    /// The `[[mouse.wheel]]` entries that give exactly the bindings in
    /// `rows`: those that are not a default, and a
    /// [`NONE`](Self::NONE) entry for each default `rows` has no binding
    /// of its widget and direction to replace. Of two rows for one widget
    /// and direction the later counts. Empty when `rows` are the defaults.
    pub fn entries_for(rows: &[Self]) -> Vec<Self> {
        let key = |b: &Self| (b.widget.clone(), b.direction.clone());
        let mut kept: Vec<&Self> = Vec::new();
        for row in rows {
            kept.retain(|k| key(k) != key(row));
            kept.push(row);
        }
        let defaults = Self::defaults();
        let mut entries: Vec<Self> = defaults
            .iter()
            .filter(|d| !kept.iter().any(|k| key(k) == key(d)))
            .map(|d| Self {
                action: Some(Self::NONE.to_string()),
                ..d.clone()
            })
            .collect();
        entries.extend(kept.into_iter().filter(|k| !defaults.contains(k)).cloned());
        entries
    }
}
