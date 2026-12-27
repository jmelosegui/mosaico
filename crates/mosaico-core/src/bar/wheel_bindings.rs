//! What a turn of the wheel over a widget of the bar runs: the
//! `[[mouse.wheel]]` bindings, over the defaults.

use std::str::FromStr;

use crate::Action;
use crate::config::{BarMouseConfig, BarScroll, WheelBinding, WidgetKind};

use super::WidgetClicks;

#[path = "wheel_rejected.rs"]
mod rejected;

pub use rejected::{RejectedWheel, WheelProblem};

/// Which way the wheel turned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WheelDirection {
    /// Up, or to the left.
    Up,
    /// Down, or to the right.
    Down,
}

impl FromStr for WheelDirection {
    type Err = String;

    /// The direction named `s`, as `[[mouse.wheel]]` names them: `"up"` or
    /// `"down"`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "up" => Ok(Self::Up),
            "down" => Ok(Self::Down),
            _ => Err(format!("unknown direction: {s}")),
        }
    }
}

/// The action each direction of the wheel runs on each kind of widget.
///
/// Built from the `[mouse]` section of `bar.toml`: the defaults
/// ([`WheelBinding::defaults`]), then each `[[mouse.wheel]]` entry in the
/// order the file lists them, which replaces the binding of the same
/// widget and direction, adds one, or with [`WheelBinding::NONE`] removes
/// it. An entry the bar cannot run is left out as if it were not there,
/// so the binding of its widget and direction stays as it was (see
/// [`rejected`](Self::rejected)). The bindings are empty unless
/// `scroll = "widgets"`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WidgetWheel {
    bindings: Vec<(WidgetKind, WheelDirection, Action)>,
}

impl WidgetWheel {
    /// What the wheel runs on the widgets with `mouse`: nothing while
    /// `[mouse] enabled` is off or `scroll` is not `"widgets"`.
    pub fn new(mouse: &BarMouseConfig) -> Self {
        let (mut wheel, _) = resolve(mouse);
        if !mouse.enabled || mouse.scroll != BarScroll::Widgets {
            wheel.bindings.clear();
        }
        wheel
    }

    /// The `[[mouse.wheel]]` entries of `mouse` the bar leaves out, in the
    /// order the file lists them, and why: a missing or unknown widget,
    /// direction or action, or an action about the focused window. The bar
    /// may only run an action that acts on a monitor, its own, or on the
    /// whole daemon. An entry that removes a binding is not left out.
    /// They are listed whatever `scroll` is.
    pub fn rejected(mouse: &BarMouseConfig) -> Vec<RejectedWheel> {
        resolve(mouse).1
    }

    /// Whether the bar takes `binding`: it names a widget, a direction and
    /// an action it can run, or [`WheelBinding::NONE`]. It is what
    /// [`rejected`](Self::rejected) leaves out that the bar does not take.
    pub(crate) fn takes(binding: &WheelBinding) -> bool {
        rejected::check(binding).is_ok()
    }

    /// The actions the wheel can run on a widget, in the order to offer
    /// them: the same as for a click, see [`WidgetClicks::actions`].
    pub fn actions() -> Vec<Action> {
        WidgetClicks::actions()
    }

    /// How many bindings there are.
    pub fn len(&self) -> usize {
        self.bindings.len()
    }

    /// Whether the wheel runs nothing on any widget.
    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }

    /// The action a turn of the wheel in `direction` runs on a widget of
    /// `kind`, if it runs one. Unlike a click, the workspaces widget takes
    /// the wheel on either side of the bar.
    pub fn action(&self, kind: WidgetKind, direction: WheelDirection) -> Option<Action> {
        self.bindings
            .iter()
            .find(|&&(k, d, _)| (k, d) == (kind, direction))
            .map(|&(_, _, action)| action)
    }

    /// Whether a turn of the wheel in some direction runs an action on a
    /// widget of `kind`, on either side of the bar.
    pub fn turns(&self, kind: WidgetKind) -> bool {
        [WheelDirection::Up, WheelDirection::Down]
            .into_iter()
            .any(|direction| self.action(kind, direction).is_some())
    }

    /// Has a turn in `direction` over `kind` run `action`, in place of what
    /// it ran, or nothing for `None`.
    fn set(&mut self, kind: WidgetKind, direction: WheelDirection, action: Option<Action>) {
        let bound = self
            .bindings
            .iter()
            .position(|&(k, d, _)| (k, d) == (kind, direction));
        match (bound, action) {
            (Some(at), Some(action)) => self.bindings[at].2 = action,
            (Some(at), None) => {
                self.bindings.remove(at);
            }
            (None, Some(action)) => self.bindings.push((kind, direction, action)),
            (None, None) => {}
        }
    }
}

/// The bindings of `mouse` over the defaults, and the entries left out.
fn resolve(mouse: &BarMouseConfig) -> (WidgetWheel, Vec<RejectedWheel>) {
    let mut wheel = WidgetWheel::default();
    let mut left_out = Vec::new();
    let defaults = WheelBinding::defaults();
    for binding in defaults.iter().chain(&mouse.wheel) {
        match rejected::check(binding) {
            Ok((kind, direction, action)) => wheel.set(kind, direction, action),
            Err(problem) => left_out.push(RejectedWheel {
                binding: binding.clone(),
                problem,
            }),
        }
    }
    (wheel, left_out)
}
