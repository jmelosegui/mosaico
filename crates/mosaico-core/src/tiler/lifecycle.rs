//! Shutdown and configuration reload.

use crate::config::{Config, WindowRule, WorkspaceMode};

use crate::WindowId;

use super::removal::untile;
use super::{Effect, Plan, Tiler};

impl Tiler {
    /// Shows every window on every workspace and gives each its normal
    /// frame back, so nothing is left hidden when the tiler stops.
    /// Borders are hidden first so they do not linger over windows.
    pub(super) fn restore_all_windows(&mut self, plan: &mut Plan) {
        self.hide_borders(plan);
        for window in self.all_windows() {
            self.undecorate(plan, window);
            plan.emit(Effect::Reveal { window });
        }
    }

    /// Applies a new configuration, then retiles.
    ///
    /// A workspace whose configured layout changed goes to the new one,
    /// and the others keep the layout they have, which may be one the
    /// user picked with `cycle-layout`, see
    /// [`follow_configured_layouts`](Self::follow_configured_layouts). A
    /// hiding strategy the platform does not have is swapped for one it
    /// has, as at startup.
    ///
    /// Global mode shows the same workspace number on every monitor, so
    /// turning it on switches every monitor to the focused monitor's
    /// workspace, the way a workspace switch does (#128). A monitor that
    /// switches is laid out as it switches, after the new settings are in
    /// place, and is not retiled again.
    pub(super) fn reload_config(&mut self, plan: &mut Plan, config: &Config) {
        self.layout.gap = config.layout.gap;
        self.layout.ratio = config.layout.ratio;
        self.follow_configured_layouts(&config.layout, &config.workspaces);
        // What the platform can do never changes, so an unchanged
        // strategy keeps the choice already made, and its warning is not
        // logged again on every edit of the config.
        if config.layout.hiding != self.configured_hiding {
            self.configured_hiding = config.layout.hiding;
            self.layout.hiding = self.hiding_support.choose(config.layout.hiding);
        }
        let turns_global = config.workspaces.mode == WorkspaceMode::Global
            && self.workspace_mode != WorkspaceMode::Global;
        self.workspace_mode = config.workspaces.mode;
        self.workspace_wrap = config.workspaces.wrap;
        self.border_config = config.borders.clone();
        self.animations = config.animations.clone();
        self.mouse.follows_focus = config.mouse.follows_focus;
        self.mouse.drag_to_swap = config.mouse.drag_to_swap;
        self.mouse.resize_splits = config.mouse.resize_splits;
        for window in self.all_windows() {
            self.decorate(plan, window);
        }
        let mut switched = Vec::new();
        if turns_global
            && let Some(idx) = self
                .monitors
                .get(self.focused_monitor)
                .map(|m| m.active_workspace)
        {
            crate::log_info!("Global mode on: every monitor shows ws {}", idx + 1);
            for mon_idx in 0..self.monitors.len() {
                let before = self.monitors[mon_idx].active_workspace;
                self.goto_workspace_on(plan, mon_idx, idx, false);
                if self.monitors[mon_idx].active_workspace != before {
                    switched.push(mon_idx);
                }
            }
        }
        for mon_idx in (0..self.monitors.len()).filter(|i| !switched.contains(i)) {
            self.apply_layout_on(plan, mon_idx);
        }
    }

    /// Replaces the window rules and lets go of windows the new rules
    /// no longer manage, see [`untile`]. One hidden by a workspace switch
    /// is shown again as it is let go, so it is not left out of view. A
    /// window the rules now float, or no longer float, moves at once, as
    /// toggling does, while one the user toggled stays as it is. An open
    /// window the old rules ignored and the new ones manage is taken in
    /// where it is (#340).
    pub(super) fn reload_rules(&mut self, plan: &mut Plan, rules: Vec<WindowRule>) {
        let floated_before = self.rule_floats(plan);
        let ignored_before = self.rule_ignored(plan);
        self.rules = rules;
        self.adopt_rejected.clear();

        let mut removals = Vec::new();
        for (mi, mon) in self.monitors.iter().enumerate() {
            for (wi, ws) in mon.workspaces.iter().enumerate() {
                for window in ws.windows().iter().chain(ws.floating()).copied() {
                    if !self.still_managed(plan, window) {
                        removals.push((mi, wi, window));
                    }
                }
            }
        }

        let mut affected: Vec<usize> = Vec::new();
        for (mi, wi, window) in removals {
            self.undecorate(plan, window);
            let ws = &mut self.monitors[mi].workspaces[wi];
            untile(plan, ws, window);
            // As when a window leaves any other way, a workspace whose
            // monocle window goes is no longer in monocle.
            if ws.monocle() && ws.monocle_window() == Some(window) {
                ws.set_monocle(false);
                ws.set_monocle_window(None);
            }
            // Shows it the way it was hidden, if it was, then forgets it.
            self.hidden_how.release(plan, window);
            // Let go, it stays on screen: managed again, it is taken in
            // where it is.
            self.found.insert(window);
            crate::log_info!("-rule {window} (unmanaged by new rules)");
            if !affected.contains(&mi) {
                affected.push(mi);
            }
        }
        for mi in self.follow_rule_floats(plan, &floated_before) {
            if !affected.contains(&mi) {
                affected.push(mi);
            }
        }
        for idx in affected {
            self.apply_layout_on(plan, idx);
        }
        for window in ignored_before {
            // Open all along, it is not being opened, whatever was
            // reported of it when it was.
            self.opening.remove(&window);
            self.adopt(plan, window, false);
            // Its focus was not followed while the rules ignored it.
            if plan.focused() == Some(window) && self.find_managed(window).is_some() {
                self.on_focused(plan, window);
            }
        }
    }

    /// The windows on screen the rules ignore, which the tiler does not
    /// manage. A window they manage that is not managed yet is not one
    /// of them: its show is still to be handled.
    fn rule_ignored(&self, plan: &Plan) -> Vec<WindowId> {
        let ignored = |window: &WindowId| {
            self.find_managed(*window).is_none()
                && (plan.candidate(*window)).is_some_and(|facts| !self.rules_manage(&facts))
        };
        plan.windows_on_screen()
            .into_iter()
            .filter(ignored)
            .collect()
    }

    /// Whether the rules still manage a window the tiler manages.
    ///
    /// A window hidden by a workspace switch is out of view by the
    /// tiler's own doing, so only the rules judge it, on what the
    /// platform says about it whether or not it is in view (#111).
    fn still_managed(&self, plan: &Plan, window: WindowId) -> bool {
        if !self.hidden_how.contains(window) {
            return self.is_tileable(plan, window);
        }
        plan.facts(window)
            .is_some_and(|facts| self.rules_manage(&facts))
    }

    /// Every managed window, tiled or floating, on every workspace of
    /// every monitor.
    fn all_windows(&self) -> Vec<WindowId> {
        self.monitors
            .iter()
            .flat_map(|m| &m.workspaces)
            .flat_map(|ws| ws.windows().iter().chain(ws.floating()).copied())
            .collect()
    }
}
