use mosaico_core::Command;

use super::context::{Context, Exit};
use super::request;

/// Pauses mosaico: new windows are left untiled and every hotkey but toggle-pause is released.
pub fn pause(cx: &mut Context) -> Exit {
    request::run(cx, &Command::PauseHotkeys)
}

/// Resumes mosaico: tiles what opened while paused and takes the hotkeys back.
pub fn unpause(cx: &mut Context) -> Exit {
    request::run(cx, &Command::UnpauseHotkeys)
}
