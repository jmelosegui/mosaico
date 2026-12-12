//! Putting the windows a [`Session`] recorded back where they were
//! (#295).

use std::collections::{HashMap, HashSet};

use crate::config::WorkspaceMode;
use crate::{WindowId, match_monitors};

use super::session::Session;
use super::{Effect, Plan, Tiler};

impl Tiler {
    /// Puts each of `windows` that `session` recorded back on its
    /// workspace, in the recorded order, and gives every monitor the
    /// record knows its workspace on screen, the layouts the user picked
    /// and monocle. Returns the windows it placed; the others are left
    /// for the caller to tile as any window at startup.
    ///
    /// A window is put back when the platform still finds it owned by the
    /// process and of the class recorded, and on the monitor of its
    /// workspace: one moved to another since the record was written, as
    /// while no daemon kept it (#299), is left where it is. A workspace's
    /// monocle comes back with its monocle window, or with none when it
    /// had none.
    pub(super) fn place_recorded(
        &mut self,
        plan: &Plan,
        session: &Session,
        windows: &[WindowId],
    ) -> HashSet<WindowId> {
        let old: Vec<_> = session.monitors.iter().map(|m| m.key.clone()).collect();
        let new: Vec<_> = self.monitors.iter().map(|m| m.key.clone()).collect();
        let matched = match_monitors(&old, &new);

        let mut slots: HashMap<WindowId, (usize, usize, usize)> = HashMap::new();
        for (mi, ri) in matched.iter().enumerate() {
            let Some(rec) = ri.map(|ri| &session.monitors[ri]) else {
                continue;
            };
            let mon = &mut self.monitors[mi];
            if rec.active < mon.workspaces.len() {
                mon.active_workspace = rec.active;
            }
            for ws in &rec.workspaces {
                let Some(target) = mon.workspaces.get_mut(ws.index) else {
                    continue;
                };
                if let Some(kind) = ws.layout {
                    target.set_layout_kind(kind);
                }
                for (pos, &window) in ws.windows.iter().enumerate() {
                    slots.insert(window, (mi, ws.index, pos));
                }
            }
        }
        // In global mode every monitor shows the same workspace: the first
        // monitor's, whatever the record has for the others, as when the
        // mode is turned on.
        if self.workspace_mode == WorkspaceMode::Global
            && let Some(active) = self.monitors.first().map(|m| m.active_workspace)
        {
            for mon in &mut self.monitors {
                mon.active_workspace = active;
            }
        }

        let mut placed: Vec<((usize, usize, usize), WindowId)> = windows
            .iter()
            .filter(|&&w| self.is_tileable(plan, w))
            .filter(|&&w| session.identities.get(&w) == plan.identity(w).as_ref())
            .filter_map(|&w| slots.get(&w).map(|&slot| (slot, w)))
            .filter(|&((mi, _, _), w)| plan.monitor_of(w) == self.monitors[mi].id)
            .collect();
        placed.sort();
        for &((mi, wi, _), window) in &placed {
            self.monitors[mi].workspaces[wi].add(window);
        }

        for (mi, ri) in matched.iter().enumerate() {
            let Some(rec) = ri.map(|ri| &session.monitors[ri]) else {
                continue;
            };
            for ws in rec.workspaces.iter().filter(|ws| ws.monocle) {
                let Some(target) = self.monitors[mi].workspaces.get_mut(ws.index) else {
                    continue;
                };
                if ws.monocle_window.is_none_or(|w| target.contains(w)) {
                    target.set_monocle(true);
                    target.set_monocle_window(ws.monocle_window);
                }
            }
        }

        let placed: HashSet<WindowId> = placed.into_iter().map(|(_, w)| w).collect();
        if !placed.is_empty() {
            crate::log_info!("put {} window(s) back where they were", placed.len());
        }
        placed
    }

    /// Puts the other windows of every workspace on screen in monocle
    /// behind its monocle window: a daemon starts with every window shown,
    /// in whatever order the stop left them, and the monocle window may
    /// not be the one that gets focus.
    pub(super) fn put_behind_monocle(&self, plan: &mut Plan) {
        for mon in &self.monitors {
            let ws = mon.active_ws();
            let Some(front) = ws
                .monocle_window()
                .filter(|&w| ws.monocle() && ws.contains(w))
            else {
                continue;
            };
            for &window in ws.windows().iter().filter(|&&w| w != front) {
                plan.emit(Effect::PutBehind {
                    window,
                    other: front,
                });
            }
        }
    }

    /// Hides the windows of every workspace out of view, as a workspace
    /// switch does: a daemon starts with every window shown.
    pub(super) fn hide_out_of_view(&mut self, plan: &mut Plan) {
        let how = self.layout.hiding;
        let hidden: Vec<WindowId> = self
            .monitors
            .iter()
            .flat_map(|mon| {
                mon.workspaces
                    .iter()
                    .enumerate()
                    .filter(move |&(wi, _)| wi != mon.active_workspace)
                    .flat_map(|(_, ws)| ws.windows().iter().copied())
            })
            .collect();
        for window in hidden {
            self.hidden_how.hide(plan, window, how);
        }
    }
}

#[cfg(test)]
#[path = "tests/session_record_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/session_moved_tests.rs"]
mod moved_tests;
