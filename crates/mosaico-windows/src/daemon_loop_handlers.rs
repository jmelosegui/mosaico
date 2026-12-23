use mosaico_core::bar::BarManager;
use mosaico_core::tiler::Enumerator;
use mosaico_core::tray::TrayNotice;

use crate::enumerate::WindowsEnumerator;
use crate::tiling::TilingManager;

use super::daemon_inputs::Inputs;

/// Processes a single event. Returns `true` if the bar should be refreshed.
///
/// Bar updates are deferred to the caller so the bar is only refreshed
/// once per batch instead of after every individual event.
pub(super) fn handle_event(
    event: mosaico_core::WindowEvent,
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    current_theme: &mut mosaico_core::config::Theme,
    _get_update: &dyn Fn() -> String,
) -> bool {
    match event {
        // A drag that starts changes nothing on the bar.
        started @ mosaico_core::WindowEvent::MoveStarted { .. } => {
            manager.handle_event(&started);
            false
        }
        mosaico_core::WindowEvent::WorkAreaChanged => {
            mosaico_core::log_info!("Work area changed (taskbar shown/hidden)");
            let bar_height = bar_mgr.bar_height();
            let indices = bar_mgr.bar_monitor_indices().to_vec();
            if let Err(e) = manager.reset_and_adjust_work_areas(bar_height, &indices) {
                mosaico_core::log_warn!("Work area changed, but {e}");
            }
            true
        }
        mosaico_core::WindowEvent::DisplayChanged => match WindowsEnumerator.monitors() {
            Ok(new_monitors) => {
                mosaico_core::log_info!("Display change detected, {} monitors", new_monitors.len());
                // Rebuild the bars first: the tiler must reserve space on
                // the monitors that have a bar *after* the change. Reading
                // the indices beforehand leaves a newly connected monitor
                // tiled underneath its bar.
                let monitor_rects: Vec<_> = new_monitors.iter().map(|m| m.work_area).collect();
                bar_mgr.rebuild_for_monitors(monitor_rects, *current_theme);
                let bar_height = bar_mgr.bar_height();
                let indices = bar_mgr.bar_monitor_indices().to_vec();
                manager.handle_display_change(new_monitors, bar_height, &indices);
                true
            }
            Err(e) => {
                mosaico_core::log_warn!("Failed to re-enumerate monitors: {}", e);
                manager.display_change_skipped();
                false
            }
        },
        other => {
            manager.handle_event(&other);
            // LocationChanged fires very frequently. The bar only follows it
            // when a window on screen goes in or out of maximized or
            // fullscreen, which decides whether the bar lets clicks through.
            let bars_changed = manager.take_bars_changed();
            bars_changed || !matches!(other, mosaico_core::WindowEvent::LocationChanged { .. })
        }
    }
}

pub(super) fn handle_reload(
    reload: mosaico_core::config::ConfigReload,
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    current_theme: &mut mosaico_core::config::Theme,
    inputs: &mut Inputs,
    get_update: &dyn Fn() -> String,
) {
    match reload {
        mosaico_core::config::ConfigReload::Config(cfg) => {
            mosaico_core::log::reconfigure(&cfg.logging);
            *current_theme = cfg.theme.resolve();
            manager.reload_config(&cfg);
            inputs.set_focus_follows_mouse(cfg.mouse.focus_follows_mouse);
            inputs.set_tray_enabled(cfg.tray.enabled);
            // A reload is the user asking to look again, so media that was
            // out of reach is tried once more. Nothing happens while it is not.
            inputs.media().recover();
            // Theme may have changed — re-resolve bar colors.
            bar_mgr.resolve_colors(*current_theme);
            bar_mgr.update(&manager.bar_states(&get_update(), manager.paused()));
        }
        mosaico_core::config::ConfigReload::Rules(rules) => {
            manager.reload_rules(rules);
        }
        mosaico_core::config::ConfigReload::Bar(bar_cfg) => {
            let new_height = bar_mgr.reload(*bar_cfg);
            bar_mgr.resolve_colors(*current_theme);
            let indices = bar_mgr.bar_monitor_indices().to_vec();
            if let Err(e) = manager.reset_and_adjust_work_areas(new_height, &indices) {
                mosaico_core::log_warn!("Bar reloaded, but {e}");
            }
            bar_mgr.update(&manager.bar_states(&get_update(), manager.paused()));
        }
        mosaico_core::config::ConfigReload::Keybindings { bindings, launches } => {
            inputs.reload_hotkeys(bindings, launches);
        }
        mosaico_core::config::ConfigReload::Invalid { file, reason } => {
            inputs.notify(&TrayNotice::invalid_config(file, &reason));
        }
    }
}

/// Redraws the bars when what the media applications report changed what
/// the media widget shows, and does nothing otherwise.
pub(super) fn handle_media_changed(
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    get_update: &dyn Fn() -> String,
) {
    if bar_mgr.media_changed() {
        bar_mgr.update(&manager.bar_states(&get_update(), manager.paused()));
    }
}

pub(super) fn handle_tick(
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    get_update: &dyn Fn() -> String,
) {
    bar_mgr.update(&manager.bar_states(&get_update(), manager.paused()));
}
