//! The media applications report to the system, through the system
//! media transport controls, watched on a thread of its own.
//!
//! Asking the system for its media sessions is asynchronous, and waiting
//! for the answer on the daemon's thread, from a bar refresh, stalls the
//! daemon. So a thread of its own asks, and asks again each time the
//! system says the sessions, the current one, or what one of them plays
//! changed. The bar only reads what that thread last found.

use std::mem;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread;

use mosaico_core::bar::{MediaPlayback, MediaSession, NowPlaying};
use mosaico_core::{Error, Result};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::core::HSTRING;

/// What the watch found so far.
#[derive(Debug, Clone)]
enum Found {
    /// The sessions, as last read.
    Sessions(Vec<MediaSession>),
    /// The system would not give its sessions, so nothing can be told.
    Unsupported,
}

/// The media sessions of the system, watched once first asked for.
pub(crate) struct MediaWatch {
    /// What the watch found. Empty until it is first asked for.
    found: OnceLock<Arc<Mutex<Found>>>,
    /// Called on the watch's thread each time what it found changes.
    changed: Arc<dyn Fn() + Send + Sync>,
}

impl MediaWatch {
    /// A watch that calls `changed` each time the sessions it found
    /// change. Nothing is watched until [`sessions`](Self::sessions) is
    /// first called, so a bar without a media widget costs nothing.
    pub(crate) fn new(changed: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            found: OnceLock::new(),
            changed: Arc::new(changed),
        }
    }

    /// The media sessions as the watch last found them, at once. The
    /// first call starts the watch, and finds none yet.
    pub(crate) fn sessions(&self) -> Result<Vec<MediaSession>> {
        let found = self.found.get_or_init(|| {
            let found = Arc::new(Mutex::new(Found::Sessions(Vec::new())));
            start(Arc::clone(&found), Arc::clone(&self.changed));
            found
        });
        match &*found.lock().unwrap_or_else(PoisonError::into_inner) {
            Found::Sessions(sessions) => Ok(sessions.clone()),
            Found::Unsupported => Err(Error::Unsupported(READING)),
        }
    }
}

/// What reading the media sessions is called in errors.
const READING: &str = "reading the media that is playing";

/// What the system said changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Signal {
    /// Sessions came or went, so each must be watched again.
    Sessions,
    /// The current session, or what a session plays, changed.
    Session,
}

/// Starts the thread that watches the sessions into `found`.
fn start(found: Arc<Mutex<Found>>, changed: Arc<dyn Fn() + Send + Sync>) {
    let watched = Arc::clone(&found);
    let spawned = thread::Builder::new()
        .name("media-watch".into())
        .spawn(move || {
            if let Err(e) = watch(&watched, changed.as_ref()) {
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

/// Watches the sessions into `found` for as long as the process runs,
/// calling `changed` each time they change. Fails when the system does
/// not give its sessions or the changes to them.
fn watch(found: &Mutex<Found>, changed: &(dyn Fn() + Send + Sync)) -> windows::core::Result<()> {
    let manager = Manager::RequestAsync()?.get()?;
    let (tx, rx) = mpsc::channel();
    manager.SessionsChanged(&TypedEventHandler::new(signal(&tx, Signal::Sessions)))?;
    manager.CurrentSessionChanged(&TypedEventHandler::new(signal(&tx, Signal::Session)))?;
    let mut watched = Watched::default();
    let mut sessions_changed = true;
    loop {
        if sessions_changed {
            watched.replace(&manager, &tx);
        }
        let now = read(&manager);
        let shown = NowPlaying::choose(&now);
        if store(found, now) {
            mosaico_core::log_debug!("the media widget shows {shown:?}");
            changed();
        }
        match next(&rx) {
            Some(signal) => sessions_changed = signal == Signal::Sessions,
            None => return Ok(()),
        }
    }
}

/// An event handler that sends `what` to `tx`.
fn signal<S, A>(
    tx: &Sender<Signal>,
    what: Signal,
) -> impl Fn(windows::core::Ref<'_, S>, windows::core::Ref<'_, A>) -> windows::core::Result<()>
+ Send
+ 'static
where
    S: windows::core::RuntimeType + 'static,
    A: windows::core::RuntimeType + 'static,
{
    let tx = tx.clone();
    move |_, _| {
        let _ = tx.send(what);
        Ok(())
    }
}

/// Waits for the system to say something changed, then takes whatever
/// else it said meanwhile: [`Signal::Sessions`] when any of it was.
/// `None` once nothing can say anything any more.
fn next(rx: &Receiver<Signal>) -> Option<Signal> {
    let mut signal = rx.recv().ok()?;
    while let Ok(more) = rx.try_recv() {
        if more == Signal::Sessions {
            signal = Signal::Sessions;
        }
    }
    Some(signal)
}

/// The sessions whose changes are watched, with the tokens that stop
/// watching what each plays and whether it plays. A token is missing when
/// that change could not be watched.
#[derive(Default)]
struct Watched(Vec<(Session, Option<i64>, Option<i64>)>);

impl Watched {
    /// Watches what each of the sessions `manager` has now plays, instead
    /// of the sessions watched so far. When the sessions cannot be had,
    /// the ones watched so far stay watched.
    fn replace(&mut self, manager: &Manager, tx: &Sender<Signal>) {
        let Ok(sessions) = manager.GetSessions() else {
            return;
        };
        for (session, properties, playback) in self.0.drain(..) {
            if let Some(token) = properties {
                let _ = session.RemoveMediaPropertiesChanged(token);
            }
            if let Some(token) = playback {
                let _ = session.RemovePlaybackInfoChanged(token);
            }
        }
        for session in &sessions {
            let properties = TypedEventHandler::new(signal(tx, Signal::Session));
            let playback = TypedEventHandler::new(signal(tx, Signal::Session));
            let properties = session.MediaPropertiesChanged(&properties).ok();
            let playback = session.PlaybackInfoChanged(&playback).ok();
            self.0.push((session, properties, playback));
        }
    }
}

/// The sessions `manager` has now. A session that cannot be read is left
/// out.
fn read(manager: &Manager) -> Vec<MediaSession> {
    let current = (manager.GetCurrentSession())
        .and_then(|session| session.SourceAppUserModelId())
        .ok();
    let Ok(sessions) = manager.GetSessions() else {
        return Vec::new();
    };
    (&sessions)
        .into_iter()
        .filter_map(|session| session_of(&session, current.as_ref()).ok())
        .collect()
}

/// What `session` plays, and whether it belongs to the application
/// `current` names. The manager hands out a new object for a session each
/// time it is asked, so sessions cannot be told apart by identity, and
/// every session of the current application counts as current.
fn session_of(session: &Session, current: Option<&HSTRING>) -> windows::core::Result<MediaSession> {
    let properties = session.TryGetMediaPropertiesAsync()?.get()?;
    let status = session.GetPlaybackInfo()?.PlaybackStatus()?;
    let app = session.SourceAppUserModelId().ok();
    Ok(MediaSession {
        artist: properties.Artist()?.to_string_lossy(),
        title: properties.Title()?.to_string_lossy(),
        playback: match status {
            Status::Playing => MediaPlayback::Playing,
            Status::Paused => MediaPlayback::Paused,
            _ => MediaPlayback::Stopped,
        },
        current: current.is_some_and(|current| app.as_ref() == Some(current)),
        ..MediaSession::default()
    })
}

/// Keeps `now` in `found`, and says whether that changes what the media
/// widget shows, so that a change to an application it does not show
/// redraws nothing. The lock is only held to swap what was kept, never
/// while the watch waits for the system or logs, so the bar can always
/// read what was found.
fn store(found: &Mutex<Found>, now: Vec<MediaSession>) -> bool {
    let shown = NowPlaying::choose(&now);
    let last = mem::replace(
        &mut *found.lock().unwrap_or_else(PoisonError::into_inner),
        Found::Sessions(now),
    );
    match last {
        Found::Sessions(last) => NowPlaying::choose(&last) != shown,
        Found::Unsupported => true,
    }
}

#[allow(dead_code)]
#[path = "media_ids.rs"]
mod ids;

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;
