//! What a [`FakePlatform`] does for transitions: it moves windows to
//! their frames on its desktop, late for a window whose application is
//! slow, and says when it does that for other changes too (see
//! `fake_desktop_frames.rs`), unless it is made a platform that cannot.

use crate::frames::{Frame, FrameControl, FrameOutcome};
use crate::id::wid;
use crate::tiler::tests::fake_desktop::{FakeWindow, Queued};
use crate::{Error, Result, WindowId};

use super::{Call, FakePlatform};

#[path = "transition_fake_tests.rs"]
mod tests;

/// How `place_frames` fails on a fake platform, if it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FrameFault {
    /// It works.
    Works,
    /// It is not supported, as on a platform without frames.
    Refused,
    /// It fails for this many more calls, as it may on a platform that has
    /// frames.
    Broken(u32),
}

impl FakePlatform {
    /// Makes this a platform that cannot move windows frame by frame.
    pub(crate) fn refuse_frames(&self) {
        self.shared.frame_fault.set(FrameFault::Refused);
    }

    /// Makes the next `calls` calls of `place_frames` fail.
    pub(crate) fn break_frames(&self, calls: u32) {
        self.shared.frame_fault.set(FrameFault::Broken(calls));
    }
}

impl FrameControl for FakePlatform {
    fn place_frames(&self, frames: &[Frame], outcomes: &mut Vec<FrameOutcome>) -> Result<()> {
        self.record(Call::PlaceFrames(frames.to_vec()));
        let now = self.shared.now.get();
        match self.shared.frame_fault.get() {
            FrameFault::Refused => {
                return Err(Error::Unsupported("moving windows frame by frame"));
            }
            FrameFault::Broken(left) if left > 0 => {
                self.shared.frame_fault.set(FrameFault::Broken(left - 1));
                let source = "the fake broke its frames".into();
                let operation = "move windows frame by frame";
                return Err(Error::Platform { operation, source });
            }
            _ => {}
        }
        let mut desktop = self.shared.desktop.borrow_mut();
        desktop.take_frames(frames, now, outcomes);
        Ok(())
    }

    fn posts_behind(&self, window: WindowId) -> bool {
        let now = self.shared.now.get();
        self.shared.desktop.borrow_mut().posts_behind(window, now)
    }

    fn reported(&self, window: WindowId) {
        let now = self.shared.now.get();
        self.shared.desktop.borrow_mut().reported(window, now);
    }

    fn caught_up(&self, window: WindowId) -> bool {
        self.shared.desktop.borrow_mut().caught_up(window)
    }

    fn drop_held_placement(&self, window: WindowId) {
        self.shared.desktop.borrow_mut().drop_held_placement(window);
    }

    fn forget(&self, window: WindowId) {
        self.shared.desktop.borrow_mut().frames.forget(window);
    }

    fn post_all_held(&self) {
        let now = self.shared.now.get();
        self.shared.desktop.borrow_mut().post_all_held(now);
    }

    fn settle_responding(&self) {
        self.record(Call::SettleResponding);
        let now = self.shared.now.get();
        self.shared.desktop.borrow_mut().settle_responding(now);
    }
}

impl FakePlatform {
    /// The application of window `id` gets to everything posted to it, in
    /// order, as one busy with something else does once it is done, with
    /// what was held back until it reported what came before: its reports
    /// are passed on to the platform, all but the last, which is the
    /// tiler's to pass on.
    pub(crate) fn catch_up(&self, id: u64) {
        let now = self.shared.now.get();
        self.shared.desktop.borrow_mut().catch_up(wid(id), now);
    }

    /// The application of window `id` gets to what is queued for it, in
    /// order, and to nothing held back for it, as its reports are not
    /// passed on.
    pub(crate) fn catch_up_queued(&self, id: u64) {
        self.shared.desktop.borrow_mut().catch_up_queued(wid(id));
    }

    /// The application of window `id` gets to what is queued for it, in
    /// order, up to and including the first `until`.
    pub(crate) fn catch_up_through(&self, id: u64, until: Queued) {
        let mut desktop = self.shared.desktop.borrow_mut();
        desktop.catch_up_through(wid(id), until);
    }

    /// The application of every window that responds and is not slow gets
    /// to what is queued for it, as it does soon after its frames stop.
    /// Gives the windows the platform reports, in the order of their ids:
    /// every one that got to something, but a silent one. Their reports
    /// are for the caller to pass on.
    pub(crate) fn catch_up_prompt(&self) -> Vec<WindowId> {
        self.catch_up_where(|w| w.frame_delay == 0)
    }

    /// The application of every window that responds gets to what is
    /// queued for it, slow or not, as [`catch_up_prompt`](Self::catch_up_prompt)
    /// has the prompt ones do.
    pub(crate) fn catch_up_responding(&self) -> Vec<WindowId> {
        self.catch_up_where(|_| true)
    }

    /// The application of every window that responds, of those `which`
    /// picks, gets to what is queued for it.
    fn catch_up_where(&self, which: impl Fn(&FakeWindow) -> bool) -> Vec<WindowId> {
        let now = self.shared.now.get();
        let mut desktop = self.shared.desktop.borrow_mut();
        let mut windows: Vec<_> = (desktop.windows.iter())
            .filter(|(_, w)| !w.hung && which(w) && (w.report_due || !w.queued.is_empty()))
            .map(|(&window, _)| window)
            .collect();
        windows.sort_by_key(|window| window.raw());
        windows.retain(|&window| {
            desktop.catch_up(window, now);
            (desktop.windows.get_mut(&window)).is_some_and(|w| std::mem::take(&mut w.report_due))
        });
        windows
    }
}

impl FakePlatform {
    /// Drops what the platform kept in the daemon's memory, as a daemon
    /// that is killed does: the changes it held back are never posted, and
    /// the next daemon knows nothing of what was posted before.
    pub(crate) fn lose_daemon_memory(&self) {
        self.shared.desktop.borrow_mut().frames = Default::default();
    }
}
