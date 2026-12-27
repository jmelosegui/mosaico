//! Reading the media sessions of the system, and passing commands on to
//! them.

use std::sync::PoisonError;
use std::sync::mpsc::Sender;

use mosaico_core::bar::{
    MediaAsked, MediaCommand, MediaControls, MediaListing, MediaPlayback, MediaSessionId,
};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};

use super::Signal;
use super::ask::{Reads, ask};
use super::ids::Ids;

/// The sessions as last read, each with the id it was given, so a command
/// can find the session it is for.
pub(super) type Listed = Vec<(MediaSessionId, Session)>;

/// An event handler that sends `what` to `tx`.
pub(super) fn signal<S, A>(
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

/// The sessions whose changes are watched, with the tokens that stop
/// watching what each plays and whether it plays. A token is missing when
/// that change could not be watched.
#[derive(Default)]
pub(super) struct Watched(Vec<(Session, Option<i64>, Option<i64>)>);

impl Watched {
    /// Watches what each of the sessions `manager` has now plays, instead
    /// of the sessions watched so far. When the sessions cannot be had,
    /// the ones watched so far stay watched.
    pub(super) fn replace(&mut self, manager: &Manager, tx: &Sender<Signal>) {
        let Ok(sessions) = manager.GetSessions() else {
            return;
        };
        self.stop();
        for session in &sessions {
            let properties = TypedEventHandler::new(signal(tx, Signal::Session));
            let playback = TypedEventHandler::new(signal(tx, Signal::Session));
            let properties = session.MediaPropertiesChanged(&properties).ok();
            let playback = session.PlaybackInfoChanged(&playback).ok();
            self.0.push((session, properties, playback));
        }
    }

    /// Stops watching every session.
    pub(super) fn stop(&mut self) {
        for (session, properties, playback) in self.0.drain(..) {
            if let Some(token) = properties {
                let _ = session.RemoveMediaPropertiesChanged(token);
            }
            if let Some(token) = playback {
                let _ = session.RemovePlaybackInfoChanged(token);
            }
        }
    }
}

/// Starts reading the sessions `manager` has now, and returns them with
/// the ids they were given, for commands to find them by.
///
/// What each session plays is asked for without waiting (see [`ask`]), so
/// this returns at once, and what arrives is put together in `reads`. A
/// session whose state cannot be read is left out, as one that does not
/// answer is until it does.
pub(super) fn start(
    manager: &Manager,
    ids: &mut Ids,
    reads: &Reads,
    tx: &Sender<Signal>,
) -> Listed {
    let current = manager.GetCurrentSession().ok();
    let current_app = current.as_ref().and_then(app_of);
    let sessions: Vec<Session> = match manager.GetSessions() {
        Ok(sessions) => (&sessions).into_iter().collect(),
        Err(_) => Vec::new(),
    };
    // A session whose application cannot be told still gets an id, as one
    // of the sessions of no application.
    let names: Vec<String> = sessions
        .iter()
        .map(|session| app_of(session).unwrap_or_default())
        .collect();
    let given = ids.assign(&names);
    let mut listings = Vec::new();
    let mut listed = Vec::new();
    for ((session, app), id) in sessions.into_iter().zip(names).zip(given) {
        if let Ok(listing) = listing_of(&session, id, app) {
            listings.push(listing);
            listed.push((id, session));
        }
    }
    let read = {
        let mut reads = reads.lock().unwrap_or_else(PoisonError::into_inner);
        reads.begin(listings, current_app)
    };
    for (id, session) in &listed {
        ask(session, read, MediaAsked::Session(*id), reads, tx);
    }
    if let Some(current) = &current {
        ask(current, read, MediaAsked::Current, reads, tx);
    }
    listed
}

/// The user model id of the application of `session`.
fn app_of(session: &Session) -> Option<String> {
    Some(session.SourceAppUserModelId().ok()?.to_string_lossy())
}

/// What `session`, which has `id` and belongs to `app`, is doing and
/// takes. Not what it plays: that is asked for apart, as the application
/// may not answer.
fn listing_of(
    session: &Session,
    id: MediaSessionId,
    app: String,
) -> windows::core::Result<MediaListing> {
    let info = session.GetPlaybackInfo()?;
    let status = info.PlaybackStatus()?;
    let playing = status == Status::Playing;
    let controls = info.Controls()?;
    Ok(MediaListing {
        id,
        app,
        playback: match status {
            Status::Playing => MediaPlayback::Playing,
            Status::Paused => MediaPlayback::Paused,
            _ => MediaPlayback::Stopped,
        },
        controls: MediaControls {
            next: controls.IsNextEnabled()?,
            previous: controls.IsPreviousEnabled()?,
            play_pause: controls.IsPlayPauseToggleEnabled()?
                || (playing && controls.IsPauseEnabled()?)
                || (!playing && controls.IsPlayEnabled()?),
        },
    })
}

/// Passes `command` on to the session `id` among `listed`. A session that
/// is not there any more is dropped without a word. The application's
/// answer is not waited for: it shows as a change to the session.
pub(super) fn send(listed: &Listed, id: MediaSessionId, command: MediaCommand) {
    let Some((_, session)) = listed.iter().find(|(listed, _)| *listed == id) else {
        return;
    };
    if let Err(e) = pass_on(session, command) {
        mosaico_core::log_debug!("the media session did not take {command:?}: {e}");
    }
}

/// Starts `command` on `session`, and lets go of the operation.
fn pass_on(session: &Session, command: MediaCommand) -> windows::core::Result<()> {
    match command {
        MediaCommand::PlayPause => {
            let info = session.GetPlaybackInfo()?;
            if info.Controls()?.IsPlayPauseToggleEnabled()? {
                session.TryTogglePlayPauseAsync().map(drop)
            } else if info.PlaybackStatus()? == Status::Playing {
                session.TryPauseAsync().map(drop)
            } else {
                session.TryPlayAsync().map(drop)
            }
        }
        MediaCommand::Next => session.TrySkipNextAsync().map(drop),
        MediaCommand::Previous => session.TrySkipPreviousAsync().map(drop),
    }
}
