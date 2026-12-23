//! The bar's scenarios: a click on a workspace label of the focused
//! monitor's bar and of another monitor's, a burst of wheel turns, which
//! the bar manager adds up to one switch, and a click on the layout
//! widget of another monitor's bar.

use std::rc::Rc;
use std::time::Instant;

use crate::action::Origin;
use crate::bar::fakes::layout::{EDGE, PILL};
use crate::bar::fakes::{FakeRenderer, FakeSystem, NoPointer};
use crate::bar::{BarManager, Button, PointerEvent};
use crate::config::{BarConfig, Theme};
use crate::{Action, Direction, Rect};

use super::super::fake_platform::FakePlatform;
use super::super::manager_support::{start, still};
use super::super::metrics_support::{Manager, Measured, on};
use super::super::{MON_H, MON_W};

/// Two windows on each of two monitors, the first of each sent to
/// workspace 4, both monitors back on workspace 1, and focus on monitor 0.
fn fourth_workspaces() -> (FakePlatform, Manager) {
    let platform = FakePlatform::new(2, &[(1, 0), (2, 0), (3, 1), (4, 1)]);
    let mut manager = start(&platform, None, &still());
    let arrange = [
        Action::SendToWorkspace(4),
        Action::GoToWorkspace(1),
        Action::Focus(Direction::Right),
        Action::SendToWorkspace(4),
        Action::GoToWorkspace(1),
        Action::Focus(Direction::Left),
    ];
    for action in &arrange {
        manager.handle_action(action);
    }
    manager.flush_pending();
    (platform, manager)
}

/// A click on the label of workspace 4 on the bar of `monitor`.
fn click(monitor: usize) -> Measured {
    on(fourth_workspaces(), |m| {
        m.handle_action_from(&Action::GoToWorkspace(4), Origin::Bar(monitor));
    })
}

/// A click on the focused monitor's bar.
pub(super) fn click_on_the_focused_monitor() -> Measured {
    click(0)
}

/// A click on the bar of the monitor without focus, which takes it.
pub(super) fn click_on_another_monitor() -> Measured {
    click(1)
}

/// Three notches turned in a burst over monitor 0's bar, each of which
/// its bar manager switches with, one workspace on, as it comes, the bar
/// showing each switch before the next notch as the daemon has it.
pub(super) fn scroll_burst() -> Measured {
    on(fourth_workspaces(), |m| {
        let renderer = FakeRenderer::default();
        let bar_wide = toml::from_str("[mouse]\nscroll = \"workspaces\"").unwrap();
        let mut bars = drawn_bars(m, &renderer, bar_wide);
        let first = renderer.ids()[0];
        let turn = PointerEvent::Wheel {
            notches: 1.0,
            x: 5,
            y: 5,
        };
        for _ in 0..3 {
            for (action, origin) in bars.pointer(first, turn, Instant::now()) {
                m.handle_action_from(&action, origin);
                bars.update(&m.bar_states("", false));
            }
        }
    })
}

/// A left click on the layout widget of the bar of the monitor without
/// focus, which its bar manager turns into a cycle of that monitor's
/// layout: focus moves there, and its four windows are laid out again.
pub(super) fn click_on_a_widget() -> Measured {
    let platform = FakePlatform::new(2, &[(1, 0), (2, 1), (3, 1), (4, 1), (5, 1)]);
    let mut manager = start(&platform, None, &still());
    manager.flush_pending();
    on((platform, manager), |m| {
        let renderer = FakeRenderer::default();
        let config: BarConfig = toml::from_str("left = [{ type = \"layout\" }]").unwrap();
        let mut bars = drawn_bars(m, &renderer, config);
        let second = renderer.ids()[1];
        let (button, x, y) = (Button::Left, EDGE + PILL / 2, 5);
        let now = Instant::now();
        bars.pointer(second, PointerEvent::Press { button, x, y }, now);
        let release = PointerEvent::Release { button, x, y };
        let asked = bars.pointer(second, release, now);
        let (action, origin) =
            (asked.into_iter().next()).expect("a click on the layout widget runs an action");
        m.handle_action_from(&action, origin);
    })
}

/// A bar with `config` on each monitor of `manager`, drawn by `renderer`
/// with what the manager has on screen.
fn drawn_bars(manager: &Manager, renderer: &FakeRenderer, config: BarConfig) -> BarManager {
    let areas = vec![
        Rect::new(0, 0, MON_W, MON_H),
        Rect::new(MON_W, 0, MON_W, MON_H),
    ];
    let system = Box::new(FakeSystem::default());
    let mut bars = BarManager::new(
        renderer.boxed(),
        system,
        Rc::new(NoPointer),
        config,
        areas,
        Theme::default(),
    );
    bars.update(&manager.bar_states("", false));
    bars
}
