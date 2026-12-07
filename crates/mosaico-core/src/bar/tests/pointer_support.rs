//! Bars drawn by the fake renderer, and the pointer on them.

use std::time::Instant;

use crate::Action;
use crate::action::Origin;
use crate::bar::fakes::layout::{EDGE, INSET, LABEL, LABEL_GAP, PILL};
use crate::bar::fakes::{FakeRenderer, FakeSystem};
use crate::bar::{BarId, BarManager, BarState, Button, PointerEvent};
use crate::config::BarConfig;

use super::super::tests::{left, right, start};

/// A manager with `config` on two monitors, drawn once.
pub(super) fn drawn(config: BarConfig, renderer: &FakeRenderer) -> BarManager {
    drawn_with(
        config,
        &[BarState::default(), BarState::default()],
        renderer,
    )
}

/// A manager with `config` on two monitors, drawn with `states`.
pub(super) fn drawn_with(
    config: BarConfig,
    states: &[BarState],
    renderer: &FakeRenderer,
) -> BarManager {
    let mut manager = start(config, &[left(), right()], renderer, &FakeSystem::default());
    manager.update(states);
    manager
}

/// Monitors showing the workspaces at `active`, from 0, of 8.
pub(super) fn showing(active: &[usize]) -> Vec<BarState> {
    active
        .iter()
        .map(|&active_workspace| BarState {
            active_workspace,
            ..BarState::default()
        })
        .collect()
}

/// The bar the manager made on `monitor` last.
pub(super) fn bar_on(renderer: &FakeRenderer, monitor: usize) -> BarId {
    let ids = renderer.ids();
    *ids.iter()
        .rev()
        .find(|id| id.monitor == monitor)
        .expect("a bar on that monitor")
}

/// The middle of the label of workspace `index`, from 0, on the default
/// bar, whose first widget is the workspaces one.
pub(super) fn label(index: usize) -> i32 {
    EDGE + INSET + index as i32 * (LABEL + LABEL_GAP) + LABEL / 2
}

pub(super) fn press(button: Button, x: i32) -> PointerEvent {
    PointerEvent::Press { button, x, y: 5 }
}

pub(super) fn release(button: Button, x: i32) -> PointerEvent {
    PointerEvent::Release { button, x, y: 5 }
}

/// What a press at `down` and a release at `up` with the left button on
/// `bar` ask for.
pub(super) fn click(
    manager: &mut BarManager,
    bar: BarId,
    down: i32,
    up: i32,
) -> Option<(Action, Origin)> {
    let now = Instant::now();
    manager.pointer(bar, press(Button::Left, down), now);
    manager.pointer(bar, release(Button::Left, up), now)
}

/// What a press and a release of `button` at `x` on `bar` ask for.
pub(super) fn clicked(
    manager: &mut BarManager,
    bar: BarId,
    button: Button,
    x: i32,
) -> Option<(Action, Origin)> {
    let now = Instant::now();
    manager.pointer(bar, press(button, x), now);
    manager.pointer(bar, release(button, x), now)
}

/// The middle of the first pill on the right of a bar 1920 pixels wide,
/// as the bars of [`drawn`] are.
pub(super) const FIRST_ON_THE_RIGHT: i32 = 1920 - EDGE - PILL / 2;

/// Turns the wheel by each of `notches` over `bar`, and returns the
/// workspace switches the turns ask for. The bars keep showing what they
/// showed: the daemon carrying the switches out is up to the test.
pub(super) fn turn(manager: &mut BarManager, bar: BarId, notches: &[f32]) -> Vec<(Action, Origin)> {
    let now = Instant::now();
    let wheel = |notches| PointerEvent::Wheel {
        notches,
        x: 5,
        y: 5,
    };
    (notches.iter())
        .filter_map(|&notches| manager.pointer(bar, wheel(notches), now))
        .collect()
}
