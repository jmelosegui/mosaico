//! The media applications report to the system, through the system
//! media transport controls, watched, and controlled, on a thread of
//! its own.
//!
//! Asking the system for its media sessions is asynchronous, and waiting
//! for the answer on the daemon's thread stalls the daemon. So a thread of
//! its own, started with the watch, asks, and asks again each time the
//! system says the sessions, the current one, or what one of them plays
//! changed. The bar only reads what that thread last found.
//!
//! Commands go the same way: the daemon hands them to the thread, which
//! passes them on to the system and does not wait for the application. What
//! the application did arrives as a change like any other.

use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};

use mosaico_core::bar::{MediaCommand, MediaControl, MediaSession, MediaSessionId};
use mosaico_core::{Error, Result};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;

use ids::Ids;
use media_sessions::{Watched, read, send, signal};
use media_thread::{Run, Thread, is_gone, start};

/// What the watch found so far.
#[derive(Debug, Clone)]
enum Found {
    /// The sessions, as last read.
    Sessions(Vec<MediaSession>),
    /// The system would not give its sessions, so nothing can be told.
    Unsupported,
}

/// The media sessions of the system, watched from the start.
pub(crate) struct MediaWatch {
    /// What the watch found.
    found: Arc<Mutex<Found>>,
    /// Called each time what the watch found changes.
    changed: Arc<dyn Fn() + Send + Sync>,
    /// What the thread runs.
    run: Arc<Run>,
    /// The thread. Replaced when the watch is started again.
    thread: Mutex<Thread>,
}

impl MediaWatch {
    /// A watch that calls `changed` each time the sessions it found
    /// change. It starts at once, so a command works the first time it is
    /// given, whether or not a bar shows media.
    pub(crate) fn new(changed: impl Fn() + Send + Sync + 'static) -> Self {
        Self::with(changed, watch)
    }

    /// A watch whose thread runs `run`.
    fn with(
        changed: impl Fn() + Send + Sync + 'static,
        run: impl Fn(
            &Mutex<Found>,
            &(dyn Fn() + Send + Sync),
            &Sender<Signal>,
            &Receiver<Signal>,
        ) -> windows::core::Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        let found = Arc::new(Mutex::new(Found::Sessions(Vec::new())));
        let changed: Arc<dyn Fn() + Send + Sync> = Arc::new(changed);
        let run: Arc<Run> = Arc::new(run);
        let thread = start(&found, &changed, &run);
        Self {
            found,
            changed,
            run,
            thread: Mutex::new(thread),
        }
    }

    /// The media sessions as the watch last found them, at once.
    pub(crate) fn sessions(&self) -> Result<Vec<MediaSession>> {
        let thread = self.thread.lock().unwrap_or_else(PoisonError::into_inner);
        match &*self.found.lock().unwrap_or_else(PoisonError::into_inner) {
            Found::Sessions(sessions) if !is_gone(&thread) => Ok(sessions.clone()),
            _ => Err(Error::Unsupported(READING)),
        }
    }

    /// Starts the thread again when it ended or never started, whether it
    /// gave up or not, and says whether it did. Never waits: a thread that
    /// ended is not joined.
    fn restart_if_dead(&self) -> bool {
        let mut thread = self.thread.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.is_dead(&thread) {
            return false;
        }
        *self.found.lock().unwrap_or_else(PoisonError::into_inner) = Found::Sessions(Vec::new());
        *thread = start(&self.found, &self.changed, &self.run);
        mosaico_core::log_info!("the media watch is started again");
        true
    }

    /// Whether the watch gave up or its thread is gone.
    fn is_dead(&self, thread: &Thread) -> bool {
        is_gone(thread)
            || matches!(
                &*self.found.lock().unwrap_or_else(PoisonError::into_inner),
                Found::Unsupported
            )
    }

    /// Waits for the thread to end, for a test that needs it gone.
    #[cfg(test)]
    fn join(&self) {
        let handle = self
            .thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .handle
            .take();
        if let Some(handle) = handle {
            let _ = handle.join();
        }
    }
}

impl Drop for MediaWatch {
    fn drop(&mut self) {
        // The thread ends on it, and was gone already if it gave up.
        let thread = self.thread.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = thread.commands.send(Signal::Stop);
    }
}

impl MediaControl for MediaWatch {
    fn send(&self, session: MediaSessionId, command: MediaCommand) -> Result<()> {
        let thread = self.thread.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_dead(&thread)
            || thread
                .commands
                .send(Signal::Command(session, command))
                .is_err()
        {
            return Err(Error::Unsupported(CONTROLLING));
        }
        Ok(())
    }

    fn recover(&self) {
        self.restart_if_dead();
    }
}

/// What reading the media sessions is called in errors.
const READING: &str = "reading the media that is playing";

/// What controlling the media sessions is called in errors.
const CONTROLLING: &str = "controlling media";

/// What the thread is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Signal {
    /// Sessions came or went, so each must be watched again.
    Sessions,
    /// A request the thread started was answered, so what was found may
    /// have more to say.
    Answered,
    /// The current session, or what a session plays, changed.
    Session,
    /// A command for a session.
    Command(MediaSessionId, MediaCommand),
    /// The watch is gone, so the thread is to end.
    Stop,
}

/// Watches the sessions into `found` until the watch is dropped, calling
/// `changed` each time they change, and passes on the commands that arrive
/// in `rx`. Fails when the system does not give its sessions or the changes
/// to them.
fn watch(
    found: &Mutex<Found>,
    changed: &(dyn Fn() + Send + Sync),
    tx: &Sender<Signal>,
    rx: &Receiver<Signal>,
) -> windows::core::Result<()> {
    let manager = Manager::RequestAsync()?.get()?;
    let sessions_token =
        manager.SessionsChanged(&TypedEventHandler::new(signal(tx, Signal::Sessions)))?;
    let current_token =
        manager.CurrentSessionChanged(&TypedEventHandler::new(signal(tx, Signal::Session)))?;
    let mut watched = Watched::default();
    let mut ids = Ids::default();
    let mut sessions_changed = true;
    loop {
        if sessions_changed {
            // Which session is which cannot be told any more.
            ids.forget();
            watched.replace(&manager, tx);
        }
        let (now, listed) = read(&manager, &mut ids);
        let count = now.len();
        if store(found, now) {
            mosaico_core::log_debug!("the media applications changed, {count} report media");
            changed();
        }
        match next(rx, |id, command| send(&listed, id, command)) {
            Some(signal) => sessions_changed = signal == Signal::Sessions,
            None => break,
        }
    }
    watched.stop();
    let _ = manager.RemoveSessionsChanged(sessions_token);
    let _ = manager.RemoveCurrentSessionChanged(current_token);
    Ok(())
}

/// Waits for the system to say something changed, passing on commands as
/// they come, then takes whatever else it said meanwhile:
/// [`Signal::Sessions`] when any of it was. A command that comes after the
/// sessions changed is dropped: core chose its session from a list that is
/// out of date, and the ids are numbered anew by the next read.
/// `None` once the watch is dropped, whatever else is waiting, or nothing
/// can say anything any more.
fn next(
    rx: &Receiver<Signal>,
    mut command: impl FnMut(MediaSessionId, MediaCommand),
) -> Option<Signal> {
    let mut signal = loop {
        match rx.recv().ok()? {
            Signal::Command(id, what) => command(id, what),
            Signal::Stop => return None,
            changed => break changed,
        }
    };
    while let Ok(more) = rx.try_recv() {
        match more {
            Signal::Command(id, what) if signal != Signal::Sessions => command(id, what),
            Signal::Command(..) => {}
            Signal::Sessions => signal = Signal::Sessions,
            Signal::Session | Signal::Answered => {}
            Signal::Stop => return None,
        }
    }
    Some(signal)
}

/// Keeps `now` in `found`, and says whether it differs at all from what
/// was kept. What a difference means for the widget is for core to say.
/// The lock is only held to compare and swap, never while the watch waits
/// for the system or logs, so the bar can always read what was found.
fn store(found: &Mutex<Found>, now: Vec<MediaSession>) -> bool {
    let mut kept = found.lock().unwrap_or_else(PoisonError::into_inner);
    if matches!(&*kept, Found::Sessions(last) if *last == now) {
        return false;
    }
    *kept = Found::Sessions(now);
    true
}

#[path = "media_ids.rs"]
mod ids;

#[path = "media_thread.rs"]
mod media_thread;

#[path = "media_sessions.rs"]
mod media_sessions;

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "media_watch_tests.rs"]
mod watch_tests;

#[cfg(test)]
#[path = "media_answered_tests.rs"]
mod answered_tests;
