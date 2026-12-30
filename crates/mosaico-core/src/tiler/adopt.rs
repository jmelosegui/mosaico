//! Deciding which windows are managed, and taking them in.

use crate::config::{self, RuleAction};

use crate::WindowId;

use super::{Plan, Tiler, WindowFacts};

impl Tiler {
    pub(super) fn is_tileable(&self, plan: &Plan, window: WindowId) -> bool {
        plan.is_visible(window) && self.passes_tiling_rules(plan, window)
    }

    /// Everything `is_tileable` checks except visibility, so a window
    /// that has been created but not shown yet can be judged.
    pub(super) fn passes_tiling_rules(&self, plan: &Plan, window: WindowId) -> bool {
        plan.candidate(window)
            .is_some_and(|facts| self.rules_manage(&facts))
    }

    /// Whether the rules manage a window with these facts, tiled or
    /// floating.
    pub(super) fn rules_manage(&self, facts: &WindowFacts) -> bool {
        self.rules_decide(facts) != RuleAction::Ignore
    }

    /// What the rules do with a window with these facts.
    pub(super) fn rules_decide(&self, facts: &WindowFacts) -> RuleAction {
        config::decide(
            &facts.class,
            &facts.title,
            &facts.path,
            facts.has_caption,
            &self.rules,
        )
    }

    /// Moves a window to the workspace of the monitor it is now on,
    /// after the user dragged it, and retiles. A window on a workspace out
    /// of view, as one whose workspace the user switched away from while
    /// they dragged it, stays where it is. Paused, a tiled window stays
    /// where the user put it, and goes back to its slot on resume.
    pub(super) fn reassign_monitor(&mut self, plan: &mut Plan, window: WindowId) {
        if self.find_floating(window).is_some() {
            self.float_moved(plan, window);
            return;
        }
        if self.held_by_pause(plan, window) {
            return;
        }
        let old = self.owning_monitor(window);
        if old.is_some() && !self.is_on_active_workspace(window) {
            return;
        }
        let new = self.monitor_index_for(plan, window);

        match (old, new) {
            (Some(from), Some(to)) if from != to => {
                self.end_monocle_for(from, window);
                self.monitors[from].active_ws_mut().remove(window);
                self.monitors[to].active_ws_mut().add(window);
                // Focus goes with the window, as a drop with
                // `drag_to_swap` on takes it.
                if self.focused_window == Some(window) {
                    self.focused_monitor = to;
                }
                self.apply_layout_on(plan, from);
                self.apply_layout_on(plan, to);
            }
            // Same monitor: retile to snap it back.
            (Some(idx), Some(_)) => self.apply_layout_on(plan, idx),
            (None, Some(to)) if self.is_tileable(plan, window) => {
                if self.floats_on_return(plan, window) {
                    self.adopt_floating(plan, window, to, false);
                    return;
                }
                self.monitors[to].active_ws_mut().add(window);
                plan.take_in(window);
                self.move_before_layout(plan, to, window);
                self.apply_layout_on(plan, to);
            }
            _ => {}
        }
    }

    /// Adopts a window, if it is tileable, from a report of its title or
    /// its focus: as a new window, unless it was on screen when the tiler
    /// started and has been since, which is taken in on the monitor it is
    /// on.
    ///
    /// A new window may set its title or take focus before its show is
    /// handled. Its creation may have been reported, and the move toward
    /// its slot on the focused monitor not landed yet (#274), or nothing
    /// may have been handled of it at all, as when the tiler has fallen
    /// behind and the window is on screen already (#332). Either way
    /// where it is says nothing.
    ///
    /// A minimized window is left alone: it is not being opened, and it is
    /// taken in when it is restored. It is known from then on, so one
    /// whose focus is reported before its restore stays where it is.
    pub(super) fn try_adopt(&mut self, plan: &mut Plan, window: WindowId) {
        if plan.is_minimized(window) {
            self.found.insert(window);
            return;
        }
        let opened = self.opening.contains(&window) || !self.found.contains(&window);
        self.adopt(plan, window, opened);
    }

    /// Adopts a window that came into view, if it is tileable: as a new
    /// window when its creation was reported, which comes before it is
    /// let into view, and otherwise on the monitor it is on.
    pub(super) fn adopt_revealed(&mut self, plan: &mut Plan, window: WindowId) {
        let opened = self.opening.contains(&window);
        self.adopt(plan, window, opened);
    }

    /// Adopts a window, if it is tileable, from a report other than its
    /// show: as a new window when it is `opened`, or onto the monitor it
    /// is on.
    pub(super) fn adopt(&mut self, plan: &mut Plan, window: WindowId, opened: bool) {
        // Rejections are not cached here: this runs for title changes,
        // which some applications report for child elements under the
        // parent window before the parent is ready.
        if !self.is_tileable(plan, window) || self.held_by_pause(plan, window) {
            return;
        }
        if opened {
            self.add_and_focus(plan, window);
            return;
        }
        let Some(idx) = self.monitor_index_for(plan, window) else {
            return;
        };
        if self.floats_on_return(plan, window) {
            self.adopt_floating(plan, window, idx, false);
            return;
        }
        if !self.monitors[idx].active_ws_mut().add(window) {
            return;
        }
        self.log_added("+adopt", plan, window, idx);
        plan.take_in(window);
        self.move_before_layout(plan, idx, window);
        self.decorate(plan, window);
        self.apply_layout_on(plan, idx);
    }

    /// Adds a window to the active workspace of the monitor the user is
    /// on (see `new_window_monitor`), so new windows appear where the
    /// user is working, and focuses it.
    pub(super) fn add_and_focus(&mut self, plan: &mut Plan, window: WindowId) {
        let idx = self.new_window_monitor(plan);
        self.add_and_focus_on(plan, window, idx, "+add");
    }

    /// Takes in a window that was restored from minimized, and focuses
    /// it, as the user asked for it.
    ///
    /// One known to be there comes back on the monitor it is on, where
    /// the system restored it, whether its restore or its focus is
    /// reported first (#334). One the tiler never saw, as one that
    /// started minimized, is being opened.
    pub(super) fn restore(&mut self, plan: &mut Plan, window: WindowId) {
        let known = self.found.contains(&window);
        match self.monitor_index_for(plan, window).filter(|_| known) {
            Some(idx) => self.add_and_focus_on(plan, window, idx, "+restore"),
            None => self.add_and_focus(plan, window),
        }
    }

    /// Adds a window to the active workspace of monitor `idx` and
    /// focuses it, logged as `verb`.
    fn add_and_focus_on(&mut self, plan: &mut Plan, window: WindowId, idx: usize, verb: &str) {
        if self.held_by_pause(plan, window) {
            return;
        }
        self.opening.remove(&window);
        if self.monitors.get(idx).is_some() && self.floats_on_return(plan, window) {
            self.adopt_floating(plan, window, idx, true);
            return;
        }
        if self.monitors.get(idx).is_none() || !self.monitors[idx].active_ws_mut().add(window) {
            return;
        }
        self.log_added(verb, plan, window, idx);
        // Focus before the layout so monocle sizes the right window,
        // and make the newest window the monocle target.
        self.focused_monitor = idx;
        self.focused_window = Some(window);
        if self.monitors[idx].active_ws().monocle() {
            self.monitors[idx]
                .active_ws_mut()
                .set_monocle_window(Some(window));
        }
        plan.take_in(window);
        self.move_before_layout(plan, idx, window);
        self.decorate(plan, window);
        self.apply_layout_on(plan, idx);
        self.focus_window(plan, window, false);
    }

    pub(super) fn log_added(&self, verb: &str, plan: &Plan, window: WindowId, idx: usize) {
        let facts = plan.candidate(window).unwrap_or_default();
        crate::log_info!(
            "{} {} [{}] \"{}\" on mon {} ws {} (now {})",
            verb,
            window,
            facts.class,
            facts.title,
            idx,
            self.monitors[idx].active_workspace + 1,
            self.monitors[idx].active_ws().len()
        );
    }
}
