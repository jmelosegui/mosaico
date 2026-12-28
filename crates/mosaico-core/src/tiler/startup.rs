//! What the tiler is started with, and the layout it starts with.

use std::collections::HashSet;
use std::time::Instant;

use crate::action::MAX_WORKSPACES;
use crate::config::{AnimationConfig, BorderConfig, LayoutConfig, WindowRule, WorkspacesConfig};
use crate::{HidingSupport, LayoutKind, WindowId};

use super::{
    Desktop, Display, Effect, MonitorState, Plan, Session, Tiler, bar_states, drag, hidden_how,
    reconnect,
};

/// Everything the tiler is configured with at startup.
#[derive(Debug, Clone, Default)]
pub struct Settings {
    /// Layout algorithm, gaps and hiding.
    pub layout: LayoutConfig,
    /// Workspace mode and per-workspace layouts.
    pub workspaces: WorkspacesConfig,
    /// Border appearance and window corners.
    pub borders: BorderConfig,
    /// Rules deciding which windows are managed.
    pub rules: Vec<WindowRule>,
    /// Whether keyboard-driven focus moves the pointer.
    pub mouse_follows_focus: bool,
    /// Whether a tiled window dropped on another tile takes its slot, or
    /// goes before it on another monitor.
    pub drag_to_swap: bool,
    /// Whether the edges of a tiled window the user resizes move the splits
    /// they border.
    pub resize_splits: bool,
    /// Whether windows move to their new place over time, and how.
    pub animations: AnimationConfig,
    /// The ways the platform can hide windows. A `layout.hiding` it does
    /// not have is swapped for one it has.
    pub hiding_support: HidingSupport,
}

impl Settings {
    /// The defaults with a gap of `gap` pixels, for tests whose windows
    /// were laid out with that gap rather than with the default's.
    #[cfg(test)]
    pub(crate) fn with_gap(gap: i32) -> Self {
        let mut settings = Self::default();
        settings.layout.gap = gap;
        settings
    }
}

impl Tiler {
    /// Starts tiling `windows` across `displays`.
    ///
    /// `displays` and `windows` are what exists right now, in the order
    /// [`Enumerator::monitors`](super::Enumerator::monitors) and
    /// [`Enumerator::windows`](super::Enumerator::windows) list them. The
    /// tiler keeps the windows the rules accept, each on the monitor it is
    /// on, and returns the effects that lay them out.
    pub fn new(
        settings: Settings,
        displays: &[Display],
        windows: &[WindowId],
        desktop: &dyn Desktop,
        now: Instant,
    ) -> (Self, Vec<Effect>) {
        Self::resume(settings, displays, windows, desktop, now, None)
    }

    /// Starts tiling as [`Tiler::new`] does, putting the windows that
    /// `session`, the record a previous daemon left, says were on other
    /// workspaces back where they were, and hiding the workspaces out of
    /// view (#295).
    pub fn resume(
        settings: Settings,
        displays: &[Display],
        windows: &[WindowId],
        desktop: &dyn Desktop,
        _now: Instant,
        session: Option<&Session>,
    ) -> (Self, Vec<Effect>) {
        let workspace_layouts: Vec<LayoutKind> = (1..=MAX_WORKSPACES)
            .map(|n| {
                settings
                    .workspaces
                    .layouts
                    .get(&n)
                    .copied()
                    .unwrap_or(settings.layout.default)
            })
            .collect();
        let monitors = displays
            .iter()
            .map(|d| MonitorState::new(d, &workspace_layouts))
            .collect();
        let mut layout = settings.layout;
        let configured_hiding = layout.hiding;
        layout.hiding = settings.hiding_support.choose(configured_hiding);

        let mut tiler = Self {
            monitors,
            workspace_layouts,
            reconnect: reconnect::ReconnectMemory::default(),
            layout,
            configured_hiding,
            hiding_support: settings.hiding_support,
            hidden_how: hidden_how::HiddenHow::default(),
            workspace_mode: settings.workspaces.mode,
            workspace_wrap: settings.workspaces.wrap,
            rules: settings.rules,
            border_config: settings.borders,
            animations: settings.animations,
            fresh: true,
            bordered: HashSet::new(),
            decorated: HashSet::new(),
            mouse: drag::Mouse::new(
                settings.mouse_follows_focus,
                settings.drag_to_swap,
                settings.resize_splits,
            ),
            focused_monitor: 0,
            focused_window: None,
            focused_maximized: false,
            filling: bar_states::Filling::default(),
            adopt_rejected: HashSet::new(),
            opening: HashSet::new(),
            found: windows.iter().copied().collect(),
            min_sizes: super::min_sizes::MinSizes::default(),
            floats: super::floating::Floats::default(),
            pause: super::pause::Pause::default(),
            drift: super::drift::Drift::default(),
        };

        let mut plan = Plan::new(desktop);
        let placed = session
            .map(|s| tiler.place_recorded(&plan, s, windows))
            .unwrap_or_default();
        for &window in windows {
            if placed.contains(&window) {
                tiler.decorate(&mut plan, window);
            } else if tiler.is_tileable(&plan, window)
                && let Some(idx) = tiler.monitor_index_for(&plan, window)
            {
                tiler.monitors[idx].active_ws_mut().add(window);
                tiler.decorate(&mut plan, window);
            }
        }
        tiler.hide_out_of_view(&mut plan);
        tiler.seed_filling(desktop);
        tiler.retile_all(&mut plan);
        tiler.put_behind_monocle(&mut plan);
        tiler.focus_initial(&mut plan, desktop.focused());
        let start = tiler.step_kind(true);
        (tiler, plan.finish(&start))
    }
}
