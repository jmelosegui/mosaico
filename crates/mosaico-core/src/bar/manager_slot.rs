//! One bar on screen, and what the manager keeps of it.

use crate::config::bar::BarConfig;

use super::super::{
    BarContent, BarId, BarState, BarSurface, ItemRegion, Press, WheelSteps, WidgetRef,
};

/// The widget the wheel last turned over, as far as the fraction of a notch
/// left over is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WheelOver {
    /// The workspace labels and the workspaces widget that holds them.
    Labels,
    /// Any other widget, by where its entry is in the config, so two of
    /// one kind are told apart.
    Widget(WidgetRef),
}

/// A bar on screen, and what the manager keeps of it for the pointer.
pub(super) struct Slot {
    /// Who the bar is.
    pub(super) id: BarId,
    surface: Box<dyn BarSurface>,
    /// Where the bar drew its items last. Empty after a failed draw and
    /// after a hide, when there is nothing to click.
    pub(super) regions: Vec<ItemRegion>,
    /// The state the bar showed last, which the wheel steps from.
    pub(super) state: BarState,
    /// Whether the tiler had a state for the bar's monitor as the bar was
    /// drawn last. A click on a bar it had none for runs nothing.
    pub(super) tiled: bool,
    /// The press a click on the bar starts with.
    pub(super) press: Press,
    /// The fraction of a notch the wheel turned over the bar and has not
    /// switched for yet.
    pub(super) wheel: WheelSteps,
    /// The workspace the wheel last took the bar to, or found it on: a
    /// fraction left over counts only while the bar still shows it.
    pub(super) wheel_from: usize,
    /// The widget the wheel last turned over with `scroll = "widgets"`,
    /// `None` after it went over nothing or the pointer left.
    wheel_over: Option<WheelOver>,
    /// Whether the bar lets the pointer through, as it does when made.
    click_through: bool,
}

impl Slot {
    /// Notes that the bar shows workspace `active`: the fraction of a notch
    /// left over is dropped once it shows one the wheel did not take it to,
    /// since its monitor was switched some other way, even if it comes back
    /// before the wheel turns again.
    pub(super) fn shows_workspace(&mut self, active: usize) {
        if active != self.wheel_from {
            self.wheel.clear();
            self.wheel_from = active;
        }
    }

    /// Notes that the wheel is over `over`: the fraction of a notch left
    /// over is dropped unless it turned over the same widget.
    pub(super) fn wheel_turns_over(&mut self, over: WheelOver) {
        if self.wheel_over != Some(over) {
            self.wheel.clear();
            self.wheel_over = Some(over);
        }
    }

    /// Notes that the wheel is over no widget: drops the fraction of a notch
    /// left over.
    pub(super) fn wheel_leaves(&mut self) {
        self.wheel.clear();
        self.wheel_over = None;
    }

    /// The bar `surface`, just made as `id`.
    pub(super) fn new(id: BarId, surface: Box<dyn BarSurface>) -> Self {
        Self {
            id,
            surface,
            regions: Vec::new(),
            state: BarState::default(),
            tiled: false,
            press: Press::default(),
            wheel: WheelSteps::default(),
            wheel_from: 0,
            wheel_over: None,
            click_through: true,
        }
    }

    /// Has the bar let the pointer through, or take it, unless it does
    /// already. One that cannot is asked again on the next refresh.
    pub(super) fn let_through(&mut self, click_through: bool) {
        if click_through == self.click_through {
            return;
        }
        match self.surface.set_click_through(click_through) {
            Ok(()) => self.click_through = click_through,
            Err(e) => crate::log_debug!(
                "Bar on monitor {} not switched to click-through {click_through}: {e}",
                self.id.monitor
            ),
        }
    }

    /// Draws `content` in the style of `config`, for a monitor in `state`,
    /// and keeps where the items went.
    pub(super) fn draw(&mut self, config: &BarConfig, content: &BarContent, state: &BarState) {
        self.state = state.clone();
        match self.surface.draw(config, content) {
            Ok(regions) => self.regions = regions,
            Err(e) => {
                self.regions.clear();
                crate::log_debug!("Bar on monitor {} not drawn: {e}", self.id.monitor);
            }
        }
    }

    /// Takes the bar off screen, with nothing left on it to click.
    pub(super) fn hide(&mut self) {
        self.regions.clear();
        if let Err(e) = self.surface.hide() {
            crate::log_debug!("Bar on monitor {} not hidden: {e}", self.id.monitor);
        }
    }
}
