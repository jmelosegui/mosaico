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

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use mosaico_core::bar::{MediaCommand, MediaControl, MediaSession, MediaSessionId};
use mosaico_core::{Error, Result};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;

use ids::Ids;
use media_sessions::{Watched, read, send, signal};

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
    /// Where commands go, to the watch's thread.
    commands: Sender<Signal>,
}

impl MediaWatch {
    /// A watch that calls `changed` each time the sessions it found
    /// change. It starts at once, so a command works the first time it is
    /// given, whether or not a bar shows media.
    pub(crate) fn new(changed: impl Fn() + Send + Sync + 'static) -> Self {
        let found = Arc::new(Mutex::new(Found::Sessions(Vec::new())));
        let (tx, rx) = mpsc::channel();
        start(Arc::clone(&found), Arc::new(changed), tx.clone(), rx);
        Self {
            found,
            commands: tx,
        }
    }

    /// The media sessions as the watch last found them, at once.
    pub(crate) fn sessions(&self) -> Result<Vec<MediaSession>> {
        match &*self.found.lock().unwrap_or_else(PoisonError::into_inner) {
            Found::Sessions(sessions) => Ok(sessions.clone()),
            Found::Unsupported => Err(Error::Unsupported(READING)),
        }
    }
}

impl Drop for MediaWatch {
    fn drop(&mut self) {
        // The thread ends on it, and was gone already if it gave up.
        let _ = self.commands.send(Signal::Stop);
    }
}

impl MediaControl for MediaWatch {
    fn send(&self, session: MediaSessionId, command: MediaCommand) -> Result<()> {
        let gave_up = matches!(
            &*self.found.lock().unwrap_or_else(PoisonError::into_inner),
            Found::Unsupported
        );
        if gave_up
            || self
                .commands
                .send(Signal::Command(session, command))
                .is_err()
        {
            return Err(Error::Unsupported(CONTROLLING));
        }
        Ok(())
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
    /// The current session, or what a session plays, changed.
    Session,
    /// A command for a session.
    Command(MediaSessionId, MediaCommand),
    /// The watch is gone, so the thread is to end.
    Stop,
}

/// What the thread was woken by, and the commands it must not run yet.
#[derive(Debug)]
struct Wake {
    /// What changed: [`Signal::Sessions`] when the sessions did.
    signal: Signal,
    /// The commands that came after the sessions changed, in order.
    deferred: Vec<(MediaSessionId, MediaCommand)>,
}

/// Starts the thread that watches the sessions into `found`, and passes
/// on the commands it is sent. `tx` is the sending end of `rx`.
fn start(
    found: Arc<Mutex<Found>>,
    changed: Arc<dyn Fn() + Send + Sync>,
    tx: Sender<Signal>,
    rx: Receiver<Signal>,
) {
    let watched = Arc::clone(&found);
    let spawned = thread::Builder::new()
        .name("media-watch".into())
        .spawn(move || {
            if let Err(e) = watch(&watched, changed.as_ref(), &tx, &rx) {
                mosaico_core::log_warn!("the media widget cannot tell what plays: {e}");
                give_up(&watched);
                changed();
            }
        });
    if let Err(e) = spawned {
        mosaico_core::log_warn!("the media widget cannot tell what plays: {e}");
        give_up(&found);
    }
}

/// Keeps in `found` that nothing can be told.
fn give_up(found: &Mutex<Found>) {
    *found.lock().unwrap_or_else(PoisonError::into_inner) = Found::Unsupported;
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
    let mut deferred = Vec::new();
    loop {
        if sessions_changed {
            watched.replace(&manager, tx);
        }
        let (now, listed) = read(&manager, &mut ids);
        let count = now.len();
        if store(found, now) {
            mosaico_core::log_debug!("the media applications changed, {count} report media");
            changed();
        }
        for (id, command) in deferred.drain(..) {
            send(&listed, id, command);
        }
        match next(rx, |id, command| send(&listed, id, command)) {
            Some(wake) => {
                sessions_changed = wake.signal == Signal::Sessions;
                deferred = wake.deferred;
            }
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
/// sessions changed is not run, for the list the thread holds is out of
/// date: it is handed back to run once the sessions are read again.
/// `None` once the watch is dropped, whatever else is waiting, or nothing
/// can say anything any more.
fn next(
    rx: &Receiver<Signal>,
    mut command: impl FnMut(MediaSessionId, MediaCommand),
) -> Option<Wake> {
    let mut signal = loop {
        match rx.recv().ok()? {
            Signal::Command(id, what) => command(id, what),
            Signal::Stop => return None,
            changed => break changed,
        }
    };
    let mut deferred = Vec::new();
    while let Ok(more) = rx.try_recv() {
        match more {
            Signal::Command(id, what) if signal == Signal::Sessions => {
                deferred.push((id, what));
            }
            Signal::Command(id, what) => command(id, what),
            Signal::Sessions => signal = Signal::Sessions,
            Signal::Session => {}
            Signal::Stop => return None,
        }
    }
    Some(Wake { signal, deferred })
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

#[path = "media_current.rs"]
mod current;

#[path = "media_ids.rs"]
mod ids;

#[path = "media_sessions.rs"]
mod media_sessions;

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;
