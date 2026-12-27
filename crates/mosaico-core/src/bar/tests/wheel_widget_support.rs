//! A bar with a widget of each kind the wheel acts on, drawn by the fake
//! renderer, and where each one is.

use crate::bar::fakes::FakeRenderer;
use crate::bar::fakes::layout::{EDGE, GAP, INSET, LABEL, LABEL_GAP, PILL};
use crate::bar::{BarManager, BarState};
use crate::config::BarConfig;

use super::super::tests::bar;
use super::support::{FIRST_ON_THE_RIGHT, drawn_playing, showing};

/// The middle of the layout widget, after the workspaces widget.
pub(super) const LAYOUT: i32 = EDGE + WORKSPACES + GAP + PILL / 2;

/// The middle of the first clock, after the layout widget.
pub(super) const CLOCK: i32 = LAYOUT + PILL + GAP;

/// The middle of the second clock.
pub(super) const OTHER_CLOCK: i32 = CLOCK + PILL + GAP;

/// The middle of the media widget, the only one on the right.
pub(super) const MEDIA: i32 = FIRST_ON_THE_RIGHT;

/// How wide the workspaces widget is, with its eight labels.
pub(super) const WORKSPACES: i32 = INSET * 2 + 8 * LABEL + 7 * LABEL_GAP;

/// A point of the workspaces widget between its labels and its edge,
/// where no label is.
pub(super) const INSIDE_WORKSPACES: i32 = EDGE + 1;

/// The bar config the tests of the wheel over widgets use, with `extra`
/// after it: the workspaces, layout and two clock widgets on the left, the
/// media widget on the right.
pub(super) fn widgets(extra: &str) -> BarConfig {
    bar(&format!(
        "left = [{{ type = \"workspaces\" }}, {{ type = \"layout\" }}, \
         {{ type = \"clock\" }}, {{ type = \"clock\", format = \"%H\" }}]\n\
         right = [{{ type = \"media\" }}]\n{extra}"
    ))
}

/// A manager with the `extra` config of [`widgets`] on two monitors, while
/// an application plays, with the bars showing the workspaces at `active`.
pub(super) fn drawn(extra: &str, active: &[usize], renderer: &FakeRenderer) -> BarManager {
    drawn_playing(widgets(extra), &showing(active), renderer)
}

/// A manager as [`drawn`] makes it, with the monitors showing `states`.
pub(super) fn drawn_states(
    extra: &str,
    states: &[BarState],
    renderer: &FakeRenderer,
) -> BarManager {
    drawn_playing(widgets(extra), states, renderer)
}
