//! The `[[mouse.wheel]]` entries a bar leaves out, and why.

use std::fmt;

use crate::Action;
use crate::action::Scope;
use crate::config::{WheelBinding, WidgetKind};

use super::super::clicks::and_list;
use super::WheelDirection;

/// An entry of `[[mouse.wheel]]` the bar leaves out, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedWheel {
    /// The entry, as the file writes it.
    pub binding: WheelBinding,
    /// Why the bar leaves it out.
    pub problem: WheelProblem,
}

/// Why the bar leaves out an entry of `[[mouse.wheel]]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WheelProblem {
    /// It has none of these keys: every key it leaves out, in the order
    /// `widget`, `direction`, `action`.
    Missing(Vec<&'static str>),
    /// The value of this key is empty.
    Empty(&'static str),
    /// No widget has the type it names.
    UnknownWidget,
    /// Its direction is not `up` or `down`.
    UnknownDirection,
    /// It names no action, for the reason given.
    UnknownAction(String),
    /// Its action acts on the focused window, which can be on another
    /// monitor than the bar the wheel turned over.
    FocusedWindow,
}

/// What `binding` has the wheel run, `None` for [`WheelBinding::NONE`],
/// which removes the binding, or why the bar cannot run it: every key it
/// leaves out, or else its first value, in the order `widget`,
/// `direction`, `action`, that is empty or that the bar does not know.
pub(super) fn check(
    binding: &WheelBinding,
) -> Result<(WidgetKind, WheelDirection, Option<Action>), WheelProblem> {
    let keys = keys(binding);
    let missing = keys.iter().filter(|(_, value)| value.is_none());
    let missing: Vec<&'static str> = missing.map(|&(key, _)| key).collect();
    let [Some(widget), Some(direction), Some(action)] = keys.map(|(_, value)| value) else {
        return Err(WheelProblem::Missing(missing));
    };
    let widget = filled("widget", widget)?;
    let kind = widget.parse().map_err(|_| WheelProblem::UnknownWidget)?;
    let direction = filled("direction", direction)?;
    let direction = direction
        .parse()
        .map_err(|_| WheelProblem::UnknownDirection)?;
    let action = filled("action", action)?;
    if action == WheelBinding::NONE {
        return Ok((kind, direction, None));
    }
    let action: Action = action.parse().map_err(WheelProblem::UnknownAction)?;
    if action.scope() == Scope::FocusedWindow {
        return Err(WheelProblem::FocusedWindow);
    }
    Ok((kind, direction, Some(action)))
}

/// The keys of `binding` and their values, in the order the bar names
/// them in.
fn keys(binding: &WheelBinding) -> [(&'static str, Option<&str>); 3] {
    [
        ("widget", binding.widget.as_deref()),
        ("direction", binding.direction.as_deref()),
        ("action", binding.action.as_deref()),
    ]
}

/// `value`, the value of `key`, unless it is empty.
fn filled<'a>(key: &'static str, value: &'a str) -> Result<&'a str, WheelProblem> {
    if value.is_empty() {
        Err(WheelProblem::Empty(key))
    } else {
        Ok(value)
    }
}

impl fmt::Display for WheelProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(keys) => {
                let nos: Vec<String> = keys.iter().map(|key| format!("no {key}")).collect();
                write!(f, "it has {}", and_list(&nos))
            }
            Self::Empty(key) => write!(f, "the {key} is empty"),
            Self::UnknownWidget => f.write_str("no widget has that type"),
            Self::UnknownDirection => f.write_str("the direction is not up or down"),
            Self::UnknownAction(why) => f.write_str(why),
            Self::FocusedWindow => f.write_str(
                "the action is about the focused window, which can be on another monitor \
                 than the bar; the wheel may only run an action on a monitor or the whole daemon",
            ),
        }
    }
}

impl fmt::Display for RejectedWheel {
    /// The entry as the file writes it, with the keys it has, and why the
    /// bar leaves it out.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let keys: Vec<String> = keys(&self.binding)
            .into_iter()
            .filter_map(|(key, value)| Some(format!("{key} = {:?}", value?)))
            .collect();
        let entry = if keys.is_empty() {
            "with no keys".to_string()
        } else {
            format!("with {}", and_list(&keys))
        };
        write!(f, "[[mouse.wheel]] {entry} is ignored: {}", self.problem)
    }
}
