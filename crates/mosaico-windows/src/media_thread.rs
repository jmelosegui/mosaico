//! The thread of the media watch, and when it counts as gone.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use super::{Found, Signal};

/// What the watch's thread runs: it watches the sessions into the found
/// value, calling the function it is given on each change, and passes on
/// the commands that arrive. It is a value so a test can stand in for the
/// system.
pub(super) type Run = dyn Fn(
        &Mutex<Found>,
        &(dyn Fn() + Send + Sync),
        &Sender<Signal>,
        &Receiver<Signal>,
    ) -> windows::core::Result<()>
    + Send
    + Sync;

/// The thread of a watch, and where commands go to it.
pub(super) struct Thread {
    /// The thread, or nothing when it could not be started.
    pub(super) handle: Option<JoinHandle<()>>,
    /// Where commands go, to the watch's thread.
    pub(super) commands: Sender<Signal>,
}

/// Whether `thread` is gone: it never started, or it ended.
pub(super) fn is_gone(thread: &Thread) -> bool {
    thread.handle.as_ref().is_none_or(JoinHandle::is_finished)
}

/// Starts the thread that runs `run` over `found`, and passes on the
/// commands it is sent.
pub(super) fn start(
    found: &Arc<Mutex<Found>>,
    changed: &Arc<dyn Fn() + Send + Sync>,
    run: &Arc<Run>,
) -> Thread {
    let (tx, rx) = mpsc::channel();
    let commands = tx.clone();
    let (watched, notify, run) = (Arc::clone(found), Arc::clone(changed), Arc::clone(run));
    let spawned = thread::Builder::new()
        .name("media-watch".into())
        .spawn(move || {
            if let Err(e) = run(&watched, notify.as_ref(), &tx, &rx) {
                mosaico_core::log_warn!("the media widget cannot tell what plays: {e}");
                give_up(&watched);
                notify();
            }
        });
    let handle = match spawned {
        Ok(handle) => Some(handle),
        Err(e) => {
            mosaico_core::log_warn!("the media widget cannot tell what plays: {e}");
            give_up(found);
            None
        }
    };
    Thread { handle, commands }
}

/// Keeps in `found` that nothing can be told.
fn give_up(found: &Mutex<Found>) {
    *found.lock().unwrap_or_else(PoisonError::into_inner) = Found::Unsupported;
}
