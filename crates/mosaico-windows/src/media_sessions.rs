//! Reading the media sessions of the system, and passing commands on to
//! them.

use std::sync::mpsc::Sender;

use mosaico_core::bar::{MediaCommand, MediaControls, MediaPlayback, MediaSession, MediaSessionId};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};

use super::Signal;
use super::current::{Current, Listing, current_of};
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

/// The sessions `manager` has now, as core knows them and as the system
/// does. A session that cannot be read is left out. At most one is marked
/// current.
pub(super) fn read(manager: &Manager, ids: &mut Ids) -> (Vec<MediaSession>, Listed) {
    let current = current_session(manager);
    let Ok(sessions) = manager.GetSessions() else {
        return (Vec::new(), Vec::new());
    };
    let sessions: Vec<Session> = (&sessions).into_iter().collect();
    // A session whose application cannot be told still gets an id, as one
    // of the sessions of no application.
    let names: Vec<String> = (sessions.iter())
        .map(|session| {
            session
                .SourceAppUserModelId()
                .unwrap_or_default()
                .to_string_lossy()
        })
        .collect();
    let given = ids.assign(&names);
    let mut read = Vec::new();
    let mut listed = Vec::new();
    let mut texts = Vec::new();
    for ((session, app), id) in sessions.into_iter().zip(names).zip(given) {
        if let Ok(now) = session_of(&session, id) {
            let text = (now.title.clone(), now.artist.clone());
            texts.push(Listing { app, text });
            read.push(now);
            listed.push((id, session));
        }
    }
    if let Some(current) = current_of(&texts, current.as_ref()) {
        read[current].current = true;
    }
    (read, listed)
}

/// What the system says of its current session, if it has one.
fn current_session(manager: &Manager) -> Option<Current> {
    let session = manager.GetCurrentSession().ok()?;
    let app = session.SourceAppUserModelId().ok()?.to_string_lossy();
    let text = || -> windows::core::Result<(String, String)> {
        let properties = session.TryGetMediaPropertiesAsync()?.get()?;
        Ok((
            properties.Title()?.to_string_lossy(),
            properties.Artist()?.to_string_lossy(),
        ))
    };
    Some(Current {
        app,
        text: text().ok(),
    })
}

/// What `session`, which has `id`, plays and takes. It is not marked
/// current: the manager hands out a new object for a session each time it
/// is asked, so sessions cannot be told apart by identity, and which one is
/// current is worked out from the whole list, by [`current_of`].
fn session_of(session: &Session, id: MediaSessionId) -> windows::core::Result<MediaSession> {
    let properties = session.TryGetMediaPropertiesAsync()?.get()?;
    let info = session.GetPlaybackInfo()?;
    let playing = info.PlaybackStatus()? == Status::Playing;
    let controls = info.Controls()?;
    Ok(MediaSession {
        id,
        artist: properties.Artist()?.to_string_lossy(),
        title: properties.Title()?.to_string_lossy(),
        playback: match info.PlaybackStatus()? {
            Status::Playing => MediaPlayback::Playing,
            Status::Paused => MediaPlayback::Paused,
            _ => MediaPlayback::Stopped,
        },
        current: false,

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
