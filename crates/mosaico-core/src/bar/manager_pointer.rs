//! What the pointer does on the bars, turned into actions.

use std::time::Instant;

use crate::Action;
use crate::action::{Origin, workspace_after};
use crate::config::{BarConfig, BarScroll, WidgetKind};

use super::super::{BarId, BarSide, BarTarget, Button, PointerEvent, WidgetClicks, WidgetRef};
use super::BarManager;
use super::slot::Slot;

impl BarManager {
    /// Takes what the pointer did on the bar `bar` at `now`, and returns
    /// the action it asks for, with the bar as its origin, if it asks for
    /// one.
    ///
    /// A click is a press and a release of a button on the same item. A
    /// left click on a workspace label goes to that workspace. Any other
    /// click runs what its button runs on the kind of widget clicked (see
    /// [`WidgetClicks`]), and a label is part of the workspaces widget.
    /// With `scroll = "workspaces"`, each whole notch the wheel turns over a
    /// bar switches its monitor as the turn that completes it comes (see
    /// [`WheelSteps`]): to the workspace as many steps from the one the bar
    /// shows, the way `goto-workspace-next` and `goto-workspace-prev` step,
    /// with `[workspaces] wrap` as the bar's state says. A step past either
    /// end without wrap switches nothing. A fraction of a notch left over is
    /// dropped by a press on the bar, and once the bar shows a workspace the
    /// wheel did not take it to, since its monitor was switched some other
    /// way.
    /// What the pointer did on a bar that is gone, because the bars were
    /// made again since, is dropped, and so is everything while
    /// `[mouse] enabled` is off. A click on the bar of a monitor the tiler
    /// had no state for as the bar was drawn runs nothing.
    pub fn pointer(
        &mut self,
        bar: BarId,
        event: PointerEvent,
        _now: Instant,
    ) -> Option<(Action, Origin)> {
        if !self.config.mouse.enabled {
            return None;
        }
        let scrolls = self.config.mouse.scroll == BarScroll::Workspaces;
        let slot = self.bars.iter_mut().find(|slot| slot.id == bar)?;
        if let PointerEvent::Wheel { notches, .. } = event {
            return scrolls.then(|| wheel_switch(slot, notches)).flatten();
        }
        if let PointerEvent::Press { .. } = event {
            slot.wheel.clear();
        }
        let (button, target) = slot.press.take(event, &slot.regions)?;
        let action = match target {
            BarTarget::Workspace(index) if button == Button::Left => {
                Action::GoToWorkspace(u8::try_from(index + 1).ok()?)
            }
            target => clicked(&self.config, target, button)?,
        };
        slot.tiled.then_some((action, Origin::Bar(bar.monitor)))
    }
}

/// The workspace switch a turn of `notches` over the bar in `slot` asks
/// for, on the bar's monitor, if it completes a step. The bar is then
/// expected to show the workspace it switches to (`Slot::shows_workspace`).
fn wheel_switch(slot: &mut Slot, notches: f32) -> Option<(Action, Origin)> {
    let state = &slot.state;
    let active = state.active_workspace;
    let steps = slot.wheel.turn(notches);
    let target = workspace_after(active, state.workspace_count, steps, state.wrap);
    if target == active {
        return None;
    }
    let n = u8::try_from(target + 1).ok()?;
    slot.wheel_from = target;
    Some((Action::GoToWorkspace(n), Origin::Bar(slot.id.monitor)))
}

/// What a click of `button` on `target` runs with `config`, other than a
/// left click on a workspace label: what the button runs on the kind of
/// widget clicked. A workspace label is part of the workspaces widget.
fn clicked(config: &BarConfig, target: BarTarget, button: Button) -> Option<Action> {
    let (kind, side) = match target {
        BarTarget::Workspace(_) => (WidgetKind::Workspaces, BarSide::Left),
        BarTarget::Widget(WidgetRef { side, index }) => {
            let widgets = match side {
                BarSide::Left => &config.left,
                BarSide::Right => &config.right,
            };
            (widgets.get(index)?.kind(), side)
        }
    };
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
