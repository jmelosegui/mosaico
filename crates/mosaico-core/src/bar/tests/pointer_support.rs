//! Bars drawn by the fake renderer, and the pointer on them.

use std::time::Instant;

use crate::Action;
use crate::action::Origin;
use crate::bar::fakes::layout::{EDGE, INSET, LABEL, LABEL_GAP, PILL};
use crate::bar::fakes::{FakeRenderer, FakeSystem};
use crate::bar::{
    BarId, BarManager, BarState, Button, MediaControls, MediaPlayback, MediaSession,
    MediaSessionId, PointerEvent,
};
use crate::config::BarConfig;

use super::super::tests::{bar, left, right, start};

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
    manager
        .pointer(bar, release(Button::Left, up), now)
        .into_iter()
        .next()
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
    manager
        .pointer(bar, release(button, x), now)
        .into_iter()
        .next()
}

/// The middle of the first pill on the right of a bar 1920 pixels wide,
/// as the bars of [`drawn`] are.
pub(super) const FIRST_ON_THE_RIGHT: i32 = 1920 - EDGE - PILL / 2;

/// A bar config whose wheel switches workspaces wherever it turns over the
/// bar, `scroll = "workspaces"`.
pub(super) fn workspace_scroll() -> BarConfig {
    bar("[mouse]\nscroll = \"workspaces\"")
}

/// Turns the wheel by each of `notches` over the bar `bar` at `x`, 5 pixels
/// down, and returns the actions the turns ask for, in order. The bars keep
/// showing what they showed: the daemon carrying the actions out is up to
/// the test.
pub(super) fn turn_at(
    manager: &mut BarManager,
    bar: BarId,
    x: i32,
    notches: &[f32],
) -> Vec<(Action, Origin)> {
    let now = Instant::now();
    let wheel = |notches| PointerEvent::Wheel { notches, x, y: 5 };
    (notches.iter())
        .flat_map(|&notches| manager.pointer(bar, wheel(notches), now))
        .collect()
}

/// Turns the wheel by each of `notches` over `bar` where no widget is, and
/// returns the actions the turns ask for.
pub(super) fn turn(manager: &mut BarManager, bar: BarId, notches: &[f32]) -> Vec<(Action, Origin)> {
    turn_at(manager, bar, 5, notches)
}

/// A manager with `config` on two monitors, drawn with `states` while an
/// application plays, so the media widget shows.
pub(super) fn drawn_playing(
    config: BarConfig,
    states: &[BarState],
    renderer: &FakeRenderer,
) -> BarManager {
    let system = FakeSystem::default();
    system.set(|machine| {
        machine.sessions = vec![MediaSession {
            id: MediaSessionId::new(1),
            artist: "Band".into(),
            title: "Song".into(),
            playback: MediaPlayback::Playing,
            current: true,
            controls: MediaControls::ALL,
        }]
    });
    let mut manager = start(config, &[left(), right()], renderer, &system);
    manager.update(states);
    manager
}
