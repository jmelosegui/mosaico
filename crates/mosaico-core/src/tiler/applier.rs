//! Applies the tiler's effects through the platform.
//!
//! Effects that change a window or move the pointer are carried out by
//! [`apply_window_effect`](super::apply_window_effect) through the
//! platform's window control, and borders and window corners by
//! [`apply_decoration_effect`](super::apply_decoration_effect) through its
//! decorations. Most effects are applied as they arrive. Two kinds are
//! held back until the daemon has read the input waiting for it, and
//! only the latest of each is applied:
//!
//! - focus changes, because focusing another application's window is a
//!   cross-process call that often takes 50-150 ms;
//! - coalesced placements from moves, so a burst of moves repaints each
//!   window once. A window's border and cursor moves wait with it, so
//!   the border never shows at a slot the window has not reached yet.
//!
//! A placement the tiler marked to animate becomes a motion instead,
//! when it still may as it is applied (`applier_motion.rs`).
//!
//! Every applied effect is recorded in [`Expectations`] so the events it
//! causes can be told apart from the user's.

use std::collections::HashSet;
use std::time::Instant;

use crate::{HidingSupport, WindowId};

use super::{Coalescer, Effect, Expectations, HiddenFile, HiddenWindows, Platform};

#[path = "applier_borders.rs"]
mod borders;
#[path = "applier_display.rs"]
mod display;
#[path = "applier_drag.rs"]
mod drag;
#[path = "applier_ends.rs"]
mod ends;
#[path = "applier_frames.rs"]
mod frames;
#[path = "applier_hidden.rs"]
mod hidden;
#[path = "applier_landing.rs"]
mod landing;
#[path = "applier_motion.rs"]
mod motion;
#[path = "applier_posted.rs"]
mod posted;
#[path = "applier_reports.rs"]
mod reports;
#[path = "applier_run.rs"]
mod run;
#[path = "applier_shows.rs"]
mod shows;
#[path = "applier_stop.rs"]
mod stop;
#[path = "applier_view.rs"]
mod view;

/// Executes effects and remembers what the OS should report back.
#[derive(Default)]
pub(super) struct Applier {
    /// Effects held back until the input waiting has been read.
    held: Coalescer,
    expectations: Expectations,
    /// Windows hidden by workspace switching, so the next daemon can
    /// show them again if this one is killed.
    hidden: HiddenWindows,
    /// Where `hidden` is kept, if the instance has a data directory.
    hidden_file: Option<HiddenFile>,
    /// Windows in `hidden` shown again, which stay in it until the
    /// platform caught up with them: a show it holds back is lost with
    /// the daemon (`applier_hidden.rs`).
    showing: HashSet<WindowId>,
    /// Windows moved on screen without waiting, whose next placement is
    /// made in full. See `run`.
    moved_on_screen: HashSet<WindowId>,
    /// The windows moving to placements that animate.
    transitions: motion::Transitions,
    /// What a display change stopped, until it is rebuilt for.
    display: display::DisplayChange,
    /// The pointer, while the user drags a window.
    pointer: drag::PointerHold,
    /// What may still be on its way to windows.
    posted: posted::Posted,
}

impl Applier {
    /// An applier that keeps its record of hidden windows in `file`, on
    /// a desktop whose ways of hiding report what `hiding` says.
    pub(super) fn new(file: Option<HiddenFile>, hiding: HidingSupport) -> Self {
        Self {
            expectations: Expectations::new(hiding),
            hidden_file: file,
            ..Self::default()
        }
    }

    fn save_hidden(&self) {
        if let Some(file) = &self.hidden_file {
            file.save(&self.hidden);
        }
    }

    /// Applies effects in order, holding back the ones that may wait. The
    /// windows they set moving form a step, which falls behind as one, and
    /// starts once all of it is applied.
    pub(super) fn apply(
        &mut self,
        effects: Vec<Effect>,
        platform: &mut dyn Platform,
        now: Instant,
    ) {
        self.begin_step();
        for effect in effects {
            if matches!(effect, Effect::Focus { .. } | Effect::FocusDesktop { .. }) {
                self.expectations.held(&effect);
            }
            if let Some(effect) = self.held.admit(effect, now) {
                self.run(&effect, platform, now);
            }
            self.release_dropped_focus();
        }
        self.start_step(now, platform.now());
    }

    /// Stops the echo filter waiting for a focus change the coalescer no
    /// longer holds, because its window left. Otherwise every later focus
    /// report would be taken for the system moving focus while ours
    /// waits.
    fn release_dropped_focus(&mut self) {
        if !self.held.holds_focus() {
            self.expectations.release_held_focus();
        }
    }

    /// When what is held back started being held, if anything is.
    pub(super) fn held_since(&self) -> Option<Instant> {
        self.held.held_since()
    }

    /// Applies everything held back, as a step of its own.
    pub(super) fn flush(&mut self, platform: &mut dyn Platform, now: Instant) {
        self.begin_step();
        self.settle_while_off(platform);
        for effect in self.held.take() {
            self.run(&effect, platform, now);
        }
        self.start_step(now, platform.now());
    }
}
