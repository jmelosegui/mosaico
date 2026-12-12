//! A window of the fake desktop.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use crate::tiler::WindowFacts;
use crate::{MinSize, Rect, WindowId};

use super::super::MON_W;
use super::Queued;

/// A window on the fake desktop.
#[derive(Debug, Clone)]
pub(crate) struct FakeWindow {
    pub(crate) visible: bool,
    pub(crate) minimized: bool,
    pub(crate) maximized: bool,
    pub(crate) cloaked: bool,
    /// Whether it is the desktop itself or another surface of the shell,
    /// which a platform leaves out of the windows on screen.
    pub(crate) shell: bool,
    pub(crate) rect: Rect,
    /// Where a restore puts the window back once it is no longer
    /// maximized: where it last was in its normal state.
    pub(crate) normal: Rect,
    pub(crate) owner: Option<WindowId>,
    pub(crate) monitor: usize,
    pub(crate) facts: Option<WindowFacts>,
    pub(crate) process: u32,
    /// Whether who owns it cannot be read for now, so `identity` finds
    /// nothing.
    pub(crate) owner_unread: bool,
    /// The thread that made it: every window made has its own.
    pub(crate) thread: u32,
    /// How many calls of `place_frames` what is queued for the window
    /// waits before its application gets to it, as for an application
    /// slow to handle it: frames, and the placements and changes of its
    /// show state queued behind them. With 0 a frame lands at once.
    pub(crate) frame_delay: usize,
    /// Whether the window takes the frames posted to it without moving,
    /// as one does with a step smaller than its pixels.
    pub(crate) absorbs_frames: bool,
    /// How many frames its application got to, whether they moved it or
    /// not.
    pub(crate) frames_taken: usize,
    /// Whether its application got to a frame whose report the daemon has
    /// not passed on yet, which it does before the next frame step.
    pub(crate) report_due: bool,
    /// Whether its reports never reach the daemon, as one that was missed.
    pub(crate) silent: bool,
    /// Whether its application is not responding, so it gets to nothing
    /// queued for it.
    pub(crate) hung: bool,
    /// Whether its application stops responding as the next placement of
    /// the window is made, before the placement gets to it.
    pub(crate) hangs_on_place: bool,
    /// How long a placement of the window keeps the caller waiting, as
    /// for an application that repaints all of itself on another monitor.
    pub(crate) place_takes: Duration,
    /// The smallest size the window says it can be, if any.
    pub(crate) min_size: Option<MinSize>,
    /// What is queued for the window, oldest first, and for how many
    /// more calls.
    pub(crate) queued: Vec<(Queued, usize)>,
}

impl FakeWindow {
    /// A visible, captioned application window on monitor `monitor`.
    pub(crate) fn app(monitor: usize) -> Self {
        static THREADS: AtomicU32 = AtomicU32::new(1);
        let rect = Rect::new(monitor as i32 * MON_W + 100, 100, 640, 480);
        Self {
            visible: true,
            minimized: false,
            maximized: false,
            cloaked: false,
            shell: false,
            rect,
            normal: rect,
            owner: None,
            monitor,
            facts: Some(WindowFacts {
                class: "App".into(),
                title: "app".into(),
                path: "/apps/app".into(),
                has_caption: true,
            }),
            process: 1000,
            owner_unread: false,
            thread: THREADS.fetch_add(1, Ordering::Relaxed),
            frame_delay: 0,
            absorbs_frames: false,
            frames_taken: 0,
            report_due: false,
            silent: false,
            hung: false,
            hangs_on_place: false,
            place_takes: Duration::ZERO,
            min_size: None,
            queued: Vec::new(),
        }
    }
}
