//! The layout the configuration gives each workspace.
//!
//! The configuration is the explicit choice, and a layout picked while
//! the tiler runs, with `cycle-layout` or by a script, is a choice for
//! the moment. A workspace starts on its configured layout and keeps a
//! picked one until the configuration says another layout for it (#337).

use crate::action::MAX_WORKSPACES;
use crate::config::{LayoutConfig, WorkspacesConfig};
use crate::{LayoutKind, Workspace};

use super::{Plan, Tiler};

/// The configured layout of every workspace, in order: its own in
/// `workspaces`, or the default of `layout`.
pub(super) fn configured_layouts(
    layout: &LayoutConfig,
    workspaces: &WorkspacesConfig,
) -> Vec<LayoutKind> {
    (1..=MAX_WORKSPACES)
        .map(|n| {
            workspaces
                .layouts
                .get(&n)
                .copied()
                .unwrap_or(layout.default)
        })
        .collect()
}

impl Tiler {
    /// Takes the configured layouts of a new configuration. A workspace
    /// whose configured layout changed goes to the new one on every
    /// monitor, in view or not, in place of a layout picked for it. One
    /// whose configured layout is the same keeps the layout it has. The
    /// caller lays the monitors out again.
    pub(super) fn follow_configured_layouts(
        &mut self,
        layout: &LayoutConfig,
        workspaces: &WorkspacesConfig,
    ) {
        let configured = configured_layouts(layout, workspaces);
        for (index, &kind) in configured.iter().enumerate() {
            if self.workspace_layouts.get(index) != Some(&kind) {
                crate::log_info!("ws {} follows its configured layout", index + 1);
                self.workspaces_numbered(index)
                    .for_each(|ws| ws.set_layout_kind(kind));
            }
        }
        self.workspace_layouts = configured;
    }

    /// Puts every workspace of every monitor back on its configured
    /// layout, in place of the ones picked since, and lays the monitors
    /// out again. The windows, the workspace on screen and monocle stay
    /// as they are, so does a split the user moved.
    pub(super) fn reset_layouts(&mut self, plan: &mut Plan) {
        for (index, kind) in self.workspace_layouts.clone().into_iter().enumerate() {
            self.workspaces_numbered(index)
                .for_each(|ws| ws.set_layout_kind(kind));
        }
        self.retile_all(plan);
    }

    /// The workspace at `index` of every monitor, connected or not.
    fn workspaces_numbered(&mut self, index: usize) -> impl Iterator<Item = &mut Workspace> {
        let connected = self.monitors.iter_mut().map(|m| &mut m.workspaces);
        connected
            .chain(self.reconnect.parked_workspaces())
            .filter_map(move |workspaces| workspaces.get_mut(index))
    }
}
