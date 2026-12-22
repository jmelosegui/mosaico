//! What the user asks for: actions from hotkeys and commands from the
//! CLI.

use mosaico_core::action::Origin;
use mosaico_core::bar::{BarManager, MediaControl};
use mosaico_core::ipc::{
    Command, DAEMON_VERSION, DaemonStatus, ErrorCode, PROTOCOL_VERSION, Response,
};

use crate::tiling::{TilingManager, TilingViews};

use super::daemon_inputs::Inputs;

/// Carries out an action from a hotkey, the CLI or a bar, which `origin`
/// says, then refreshes the bar.
///
/// Fails only when something the action needed reported an error, which
/// is logged here, whoever sent the action. An action with nothing to act
/// on, such as focusing left at the left edge, does nothing and succeeds.
pub(super) fn carry_out(
    action: mosaico_core::Action,
    origin: Origin,
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    inputs: &mut Inputs,
    get_update: &dyn Fn() -> String,
) -> mosaico_core::Result<()> {
    let was_paused = manager.paused();
    let done = run_action(&action, origin, manager, bar_mgr, inputs.media());
    follow_pause(inputs, was_paused, manager.paused());
    if let Err(e) = &done {
        mosaico_core::log_warn!("{action}: {e}");
    }
    bar_mgr.update(&manager.bar_states(&get_update(), manager.paused()));
    done
}

/// Carries out a press of the launch binding at `index`, tells how it
/// went, then refreshes the bar.
pub(super) fn launch(
    index: usize,
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    inputs: &Inputs,
    get_update: &dyn Fn() -> String,
) {
    let Some((binding, launcher)) = inputs.launch(index) else {
        mosaico_core::log_warn!("No launch binding at position {index}");
        return;
    };
    let outcome = manager.launch(binding, launcher);
    inputs.report_launch(binding, &outcome);
    bar_mgr.update(&manager.bar_states(&get_update(), manager.paused()));
}

/// Pauses or resumes the hotkeys and the tray icon when the tiler went
/// from paused `was` to paused `now`. The tiler decides what a pause
/// means for the windows; the hotkeys and the icon are the platform's.
fn follow_pause(inputs: &mut Inputs, was: bool, now: bool) {
    match (was, now) {
        (false, true) => {
            inputs.pause_hotkeys();
            mosaico_core::log_info!("Mosaico paused");
        }
        (true, false) => {
            inputs.unpause_hotkeys();
            mosaico_core::log_info!("Mosaico resumed");
        }
        _ => {}
    }
}

/// Pauses or resumes, as `mosaico pause` and `mosaico unpause` ask, and
/// answers with what `message` says.
fn set_paused(
    paused: bool,
    message: &str,
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    inputs: &mut Inputs,
    get_update: &dyn Fn() -> String,
) -> Response {
    let was_paused = manager.paused();
    manager.set_paused(paused);
    follow_pause(inputs, was_paused, manager.paused());
    bar_mgr.update(&manager.bar_states(&get_update(), manager.paused()));
    Response::ok_with_message(message)
}

/// Runs an action: a media action goes to the media applications through
/// `media`, as the bar decides, and any other to the tiling manager.
///
/// Retile re-reads the OS work areas and re-reserves the bar before
/// laying windows out again, so it repairs a tiling area that went stale
/// (e.g. after a monitor reconnect) instead of re-applying it. When the
/// monitors cannot be read it still retiles, and reports why. The
/// retile itself then runs as the action, which also has every border
/// drawn from scratch.
fn run_action(
    action: &mosaico_core::Action,
    origin: Origin,
    manager: &mut TilingManager,
    bar_mgr: &BarManager,
    media: &dyn MediaControl,
) -> mosaico_core::Result<()> {
    if let Some(command) = action.media() {
        return bar_mgr.media(media, command, origin);
    }
    if *action == mosaico_core::Action::Retile {
        mosaico_core::log_info!("Retile: re-reading work areas");
        let indices = bar_mgr.bar_monitor_indices().to_vec();
        let reread = manager.reset_and_adjust_work_areas(bar_mgr.bar_height(), &indices);
        manager.handle_action_from(action, origin);
        manager.refresh_visible_windows();
        return reread;
    }
    manager.handle_action_from(action, origin);
    Ok(())
}

pub(super) fn handle_command(
    command: &Command,
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    inputs: &mut Inputs,
    get_update: &dyn Fn() -> String,
) -> Option<Response> {
    match command {
        Command::Stop => {
            mosaico_core::log_info!("Stop command received, shutting down");
            Some(Response::ok_with_message("Daemon stopping"))
        }
        Command::Status => {
            let windows = manager.window_count();
            let status = DaemonStatus {
                version: DAEMON_VERSION.to_string(),
                protocol: PROTOCOL_VERSION,
                windows,
            };
            let msg = format!("Daemon is running, managing {windows} windows");
            Some(Response::ok_with_message(msg).with_data(&status))
        }
        Command::Action { action } => {
            let done = carry_out(
                *action,
                Origin::Focused,
                manager,
                bar_mgr,
                inputs,
                get_update,
            );
            Some(match done {
                Ok(()) => Response::ok(),
                Err(e) => Response::failed(&e),
            })
        }
        Command::Inspect => {
            // The text for people, the same state as data for programs.
            let snapshot = manager.snapshot();
            Some(Response::ok_with_message(snapshot.to_string()).with_data(&snapshot))
        }
        Command::State => Some(Response::ok().with_data(&manager.snapshot())),
        // The main loop answers subscriptions, where the publisher is.
        Command::Subscribe { .. } => Some(Response::error(
            ErrorCode::Failed,
            "subscriptions are answered by the daemon loop",
        )),
        Command::Order { order } => {
            let known = manager.order(order.clone());
            bar_mgr.update(&manager.bar_states(&get_update(), manager.paused()));
            Some(if known {
                Response::ok()
            } else {
                Response::error(ErrorCode::NotFound, "no such window, monitor or workspace")
            })
        }
        Command::PauseHotkeys => Some(set_paused(
            true,
            "Mosaico paused",
            manager,
            bar_mgr,
            inputs,
            get_update,
        )),
        Command::UnpauseHotkeys => Some(set_paused(
            false,
            "Mosaico resumed",
            manager,
            bar_mgr,
            inputs,
            get_update,
        )),
    }
}
