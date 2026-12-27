//! What the pointer does on the bars: the sink the bars report to, and
//! the actions their clicks and the wheel ask for.

use std::sync::mpsc::Sender;
use std::time::Instant;

use mosaico_core::bar::{BarId, BarManager, PointerEvent, PointerSink};

use crate::tiling::TilingManager;

use super::daemon_inputs::Inputs;
use super::daemon_loop_commands::carry_out;
use super::daemon_types::DaemonMsg;

/// Puts what the pointer does on a bar on the daemon's queue, so it runs
/// on the main loop in order with the hotkeys and commands, against the
/// state the bar shows.
pub(super) struct ChannelSink(pub(super) Sender<DaemonMsg>);

impl PointerSink for ChannelSink {
    fn send(&self, bar: BarId, event: PointerEvent) {
        // The queue only goes away as the daemon stops.
        let _ = self.0.send(DaemonMsg::BarPointer(bar, event));
    }
}

/// Carries out the actions a click on a bar, or a turn of the wheel over it,
/// asks for, in order, the way a hotkey's is carried out, on the bar's monitor.
/// The bar keeps working while mosaico is paused, as the CLI does.
pub(super) fn handle_pointer(
    bar: BarId,
    event: PointerEvent,
    manager: &mut TilingManager,
    bar_mgr: &mut BarManager,
    inputs: &mut Inputs,
    get_update: &dyn Fn() -> String,
) {
    for (action, origin) in bar_mgr.pointer(bar, event, Instant::now()) {
        let _ = carry_out(action, origin, manager, bar_mgr, inputs, get_update);
    }
}
