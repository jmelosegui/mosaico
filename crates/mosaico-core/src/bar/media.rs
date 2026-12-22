//! The applications that report media to the system, and the contract
//! that controls them.

use crate::Result;

/// Which application a [`MediaSession`] is, among those that report
/// media to the system.
///
/// # Contract for platform implementations
///
/// - The platform makes the ids up. Core only compares them and hands
///   them back, through [`MediaControl::send`].
/// - The id stays the same for as long as the platform can tell it is
///   the same application's media, whatever it plays, whether it plays,
///   whether it is the current one. When the platform cannot tell, for
///   instance because the system lists applications without naming them
///   apart, it gives a new id rather than risk naming another
///   application, and core then drops what it had for the old one.
/// - Two applications reported at the same time never share an id, and an
///   id is not given to another application while the daemon runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct MediaSessionId(u64);

impl MediaSessionId {
    /// The id a platform numbers `raw`.
    pub fn new(raw: u64) -> Self {
        Self(raw)
    }
}

/// What an application is doing with the media it has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MediaPlayback {
    /// It plays.
    Playing,
    /// It stopped where it was, and can go on from there.
    Paused,
    /// Anything else: stopped, closed, still opening.
    #[default]
    Stopped,
}

/// What can be asked of the media of an application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaCommand {
    /// Pause it while it plays, play it otherwise.
    PlayPause,
    /// Skip to what comes after.
    Next,
    /// Go back to what came before.
    Previous,
}

/// The commands an application takes right now. An application may take
/// none: a live stream cannot be skipped, and some only report.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MediaControls {
    /// Whether it takes [`MediaCommand::PlayPause`].
    pub play_pause: bool,
    /// Whether it takes [`MediaCommand::Next`].
    pub next: bool,
    /// Whether it takes [`MediaCommand::Previous`].
    pub previous: bool,
}

impl MediaControls {
    /// Every command.
    pub const ALL: Self = Self {
        play_pause: true,
        next: true,
        previous: true,
    };

    /// Whether the application takes `command`.
    pub fn takes(self, command: MediaCommand) -> bool {
        match command {
            MediaCommand::PlayPause => self.play_pause,
            MediaCommand::Next => self.next,
            MediaCommand::Previous => self.previous,
        }
    }
}

/// An application that reports media to the system, as the platform last
/// heard from it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaSession {
    /// Which application it is, see [`MediaSessionId`].
    pub id: MediaSessionId,
    /// Who made what it has. Empty when the application does not say.
    pub artist: String,
    /// What it has. Empty when the application does not say.
    pub title: String,
    /// What it is doing with it.
    pub playback: MediaPlayback,
    /// Whether the system takes it as the current one, the one its own
    /// media keys act on.
    pub current: bool,
    /// The commands it takes right now.
    pub controls: MediaControls,
}

/// Controls the media of the applications that report it to the system.
///
/// Core decides which application a command goes to, the one the media
/// widget shows (see [`NowPlaying::choose`](super::NowPlaying::choose)),
/// and never sends a command the application says it does not take. A
/// platform only passes the command on.
///
/// # Contract for platform implementations
///
/// - [`send`](Self::send) is called on the daemon's own thread, so it
///   must return at once. Never wait for the application to answer, or to
///   carry the command out.
/// - `Ok` means the platform took the command to pass it on, which it
///   may do from a thread of its own. It does not mean the command reached
///   the application, or that the application did anything. What it did shows as a change to the sessions the platform
///   reports through
///   [`SystemInfo::media_sessions`](super::SystemInfo::media_sessions),
///   and core never assumes one.
/// - A command for a session that is gone by the time it is passed on is
///   dropped, and is not an error.
/// - A platform that cannot control media returns
///   [`Error::Unsupported`](crate::Error::Unsupported).
pub trait MediaControl {
    /// Asks the application `session` to carry out `command`.
    fn send(&self, session: MediaSessionId, command: MediaCommand) -> Result<()>;

    /// Tries again to reach the system's media after the platform gave up
    /// on it, so the applications can be read and controlled again.
    ///
    /// The daemon calls it when a media action finds media out of reach,
    /// and when the config reloads, never on a timer.
    ///
    /// # Contract for platform implementations
    ///
    /// - It does nothing while media can be reached.
    /// - It is called on the daemon's own thread and must return at once,
    ///   never waiting to learn whether it worked.
    /// - Whether it worked shows later, in what
    ///   [`SystemInfo::media_sessions`](super::SystemInfo::media_sessions)
    ///   reports.
    /// - A platform that can never reach media does nothing.
    fn recover(&self);
}
