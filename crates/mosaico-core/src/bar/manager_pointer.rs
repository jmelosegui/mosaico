//! What the pointer does on the bars, turned into actions.

use std::time::Instant;

use crate::Action;
use crate::action::{Origin, workspace_after};
use crate::config::{BarConfig, BarScroll, WidgetKind};

use super::super::{
    BarId, BarSide, BarTarget, Button, PointerEvent, WheelDirection, WidgetClicks, WidgetRef,
    WidgetWheel, hit,
};
use super::BarManager;
use super::slot::{Slot, WheelOver};

impl BarManager {
    /// Takes what the pointer did on the bar `bar` at `now`, and returns
    /// the actions it asks for, in the order to carry them out, each with
    /// the bar as its origin. Empty when it asks for nothing.
    ///
    /// A click is a press and a release of a button on the same item. A
    /// left click on a workspace label goes to that workspace. Any other
    /// click runs what its button runs on the kind of widget clicked (see
    /// [`WidgetClicks`]), and a label is part of the workspaces widget.
    /// A click asks for one action.
    ///
    /// What the wheel does depends on `[mouse] scroll`, and a turn counts
    /// in whole notches as the turn that completes each one comes (see
    /// [`WheelSteps`](super::super::WheelSteps)), a report completing
    /// [`WheelSteps::MOST`](super::super::WheelSteps::MOST) at the most,
    /// whatever it says it turned:
    ///
    /// - `"none"`: nothing.
    /// - `"workspaces"`: each whole notch over the bar, wherever on it,
    ///   switches its monitor. A report asks for one switch to the
    ///   workspace as many steps from the one the bar shows, the way
    ///   `goto-workspace-next` and `goto-workspace-prev` step, with
    ///   `[workspaces] wrap` as the bar's state says. A step past either
    ///   end without wrap switches nothing. A fraction of a notch left
    ///   over is dropped by a press on the bar, and once the bar shows a
    ///   workspace the wheel did not take it to, since its monitor was
    ///   switched some other way.
    /// - `"widgets"`: the wheel acts on the widget under the pointer, a
    ///   workspace label being part of the workspaces widget. Over no
    ///   widget, or over a kind with no binding for the direction of the
    ///   step the turn completes (see [`WidgetWheel`]), it asks for
    ///   nothing. Otherwise it asks for the bound action once for each
    ///   whole notch the report completes, so a report of several notches
    ///   asks for several actions. The exception is
    ///   `goto-workspace-next` and `goto-workspace-prev`, which a report
    ///   turns into one switch, stepping from the workspace the bar shows
    ///   as the `"workspaces"` wheel does. A fraction of a notch does not
    ///   carry from one widget to another: it is dropped when the wheel
    ///   goes over another widget, over no widget, when the pointer leaves
    ///   the bar, on a press, and once the bar shows a workspace the
    ///   wheel did not take it to. Two widgets of one kind are two
    ///   widgets, the labels and what holds them are one.
    ///
    /// What the pointer did on a bar that is gone, because the bars were
    /// made again since, is dropped, and so is everything while
    /// `[mouse] enabled` is off. A click, or a turn over a widget, on the
    /// bar of a monitor the tiler had no state for as the bar was drawn
    /// asks for nothing.
    pub fn pointer(
        &mut self,
        bar: BarId,
        event: PointerEvent,
        _now: Instant,
    ) -> Vec<(Action, Origin)> {
        if !self.config.mouse.enabled {
            return Vec::new();
        }
        let scroll = self.config.mouse.scroll;
        let Some(slot) = self.bars.iter_mut().find(|slot| slot.id == bar) else {
            return Vec::new();
        };
        match event {
            PointerEvent::Wheel { notches, x, y } => {
                return match scroll {
                    BarScroll::Workspaces => {
                        let steps = slot.wheel.turn(notches);
                        wheel_switch(slot, steps).into_iter().collect()
                    }
                    BarScroll::Widgets => widget_wheel(slot, &self.config, notches, x, y),
                    BarScroll::None => Vec::new(),
                };
            }
            PointerEvent::Press { .. } => slot.wheel.clear(),
            PointerEvent::Leave if scroll == BarScroll::Widgets => slot.wheel_leaves(),
            _ => {}
        }
        let Some((button, target)) = slot.press.take(event, &slot.regions) else {
            return Vec::new();
        };
        let action = match target {
            BarTarget::Workspace(index) if button == Button::Left => {
                u8::try_from(index + 1).ok().map(Action::GoToWorkspace)
            }
            target => clicked(&self.config, target, button),
        };
        match action {
            Some(action) if slot.tiled => vec![(action, Origin::Bar(bar.monitor))],
            _ => Vec::new(),
        }
    }
}

/// The workspace switch `steps` whole steps of the wheel over the bar in
/// `slot` ask for, on the bar's monitor, if they ask for one: positive
/// steps go on from the workspace the bar shows, negative ones back. The
/// bar is then expected to show the workspace it switches to
/// (`Slot::shows_workspace`).
fn wheel_switch(slot: &mut Slot, steps: i32) -> Option<(Action, Origin)> {
    let state = &slot.state;
    let active = state.active_workspace;
    let target = workspace_after(active, state.workspace_count, steps, state.wrap);
    if target == active {
        return None;
    }
    let n = u8::try_from(target + 1).ok()?;
    slot.wheel_from = target;
    Some((Action::GoToWorkspace(n), Origin::Bar(slot.id.monitor)))
}

/// What a turn of `notches` at (`x`, `y`) over the bar in `slot` asks for
/// with `scroll = "widgets"`.
fn widget_wheel(
    slot: &mut Slot,
    config: &BarConfig,
    notches: f32,
    x: i32,
    y: i32,
) -> Vec<(Action, Origin)> {
    let under = hit(&slot.regions, x, y).and_then(|region| wheel_target(config, region.target));
    let Some((over, kind)) = under.filter(|_| slot.tiled) else {
        slot.wheel_leaves();
        return Vec::new();
    };
    slot.wheel_turns_over(over);
    let steps = slot.wheel.turn(notches);
    if steps == 0 {
        return Vec::new();
    }
    let direction = if steps < 0 {
        WheelDirection::Up
    } else {
        WheelDirection::Down
    };
    let Some(action) = WidgetWheel::new(&config.mouse).action(kind, direction) else {
        return Vec::new();
    };
    let count = steps.abs();
    match action {
        Action::GoToWorkspaceNext => wheel_switch(slot, count).into_iter().collect(),
        Action::GoToWorkspacePrev => wheel_switch(slot, -count).into_iter().collect(),
        action => {
            let asked = (action, Origin::Bar(slot.id.monitor));
            vec![asked; count.unsigned_abs() as usize]
        }
    }
}

/// The widget the wheel turns over when it is over `target`, and its
/// kind. The workspace labels and the workspaces widget on the left that
/// holds them are one widget.
fn wheel_target(config: &BarConfig, target: BarTarget) -> Option<(WheelOver, WidgetKind)> {
    let (kind, side) = widget_of(config, target)?;
    let over = match (target, kind, side) {
        (BarTarget::Workspace(_), ..) | (_, WidgetKind::Workspaces, BarSide::Left) => {
            WheelOver::Labels
        }
        (BarTarget::Widget(widget), ..) => WheelOver::Widget(widget),
    };
    Some((over, kind))
}

/// The kind of widget `target` is part of, and the side it is drawn on. A
/// workspace label is part of the workspaces widget.
fn widget_of(config: &BarConfig, target: BarTarget) -> Option<(WidgetKind, BarSide)> {
    match target {
        BarTarget::Workspace(_) => Some((WidgetKind::Workspaces, BarSide::Left)),
        BarTarget::Widget(WidgetRef { side, index }) => {
            let widgets = match side {
                BarSide::Left => &config.left,
                BarSide::Right => &config.right,
            };
            Some((widgets.get(index)?.kind(), side))
        }
    }
}

/// What a click of `button` on `target` runs with `config`, other than a
/// left click on a workspace label: what the button runs on the kind of
/// widget clicked. A workspace label is part of the workspaces widget.
fn clicked(config: &BarConfig, target: BarTarget, button: Button) -> Option<Action> {
    let (kind, side) = widget_of(config, target)?;
    WidgetClicks::new(&config.mouse).action(kind, side, button)
}

#[cfg(test)]
#[path = "tests/pointer_support.rs"]
mod support;

#[cfg(test)]
#[path = "tests/pointer_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/pointer_stale_tests.rs"]
mod stale_tests;

#[cfg(test)]
#[path = "tests/wheel_manager_tests.rs"]
mod wheel_tests;

#[cfg(test)]
#[path = "tests/wheel_notch_tests.rs"]
mod wheel_notch_tests;

#[cfg(test)]
#[path = "tests/wheel_drop_tests.rs"]
mod wheel_drop_tests;

#[cfg(test)]
#[path = "tests/click_through_tests.rs"]
mod click_through_tests;

#[cfg(test)]
#[path = "tests/widget_click_tests.rs"]
mod widget_tests;

#[cfg(test)]
#[path = "tests/wheel_widget_support.rs"]
mod wheel_widget_support;

#[cfg(test)]
#[path = "tests/wheel_widget_tests.rs"]
mod wheel_widget_tests;

#[cfg(test)]
#[path = "tests/wheel_widget_fraction_tests.rs"]
mod wheel_widget_fraction_tests;

#[cfg(test)]
#[path = "tests/wheel_widget_scroll_tests.rs"]
mod wheel_widget_scroll_tests;

#[cfg(test)]
#[path = "tests/wheel_widget_bound_tests.rs"]
mod wheel_widget_bound_tests;
