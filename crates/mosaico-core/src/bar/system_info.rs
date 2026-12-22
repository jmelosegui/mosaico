//! What the bar's system widgets read from the machine.

use crate::Result;

use super::{LocalTime, MediaControls, MediaPlayback, MediaSession, MediaSessionId};

/// Readings of the machine for the bar's system widgets.
///
/// Platforms report raw values. Core turns them into what the widgets
/// show, so every platform shows the same thing.
///
/// # Contract for platform implementations
///
/// - Every method only reads. None may change anything.
/// - The daemon calls these on its own thread at least once a second, so
///   each must return at once. Never wait on another process or on a
///   request that can take long.
/// - [`cpu_times`](Self::cpu_times) counts processor time from a fixed
///   point, such as boot, summed over every processor. Both counters only
///   grow, share one unit, and `idle` never exceeds `total`. Core turns
///   two readings into a percentage, see [`CpuTracker`](super::CpuTracker).
/// - [`memory_usage`](Self::memory_usage) is the share of physical memory
///   in use, from 0 to 100, as the OS itself reports it.
/// - [`media_sessions`](Self::media_sessions) lists every application
///   that reports media to the system, playing or not, and is empty when
///   there is none. It returns
///   [`Error::Unsupported`](crate::Error::Unsupported) when the platform
///   cannot tell, and the media widget stays hidden then. Core picks what
///   the widget shows, see [`NowPlaying::choose`]. A platform that gathers
///   the sessions in the background may report them as it last found
///   them, and none until it first has them. It should tell the daemon
///   when they change so the bars redraw at once, and the daemon then asks
///   [`BarManager::media_changed`](super::BarManager::media_changed).
/// - [`local_time`](Self::local_time) cannot fail. A platform that cannot
///   read the user's time zone reports UTC.
pub trait SystemInfo {
    /// Processor time spent idle, and in total.
    fn cpu_times(&self) -> Result<CpuTimes>;

    /// Share of physical memory in use, from 0 to 100.
    fn memory_usage(&self) -> Result<u32>;

    /// The applications that report media to the system.
    fn media_sessions(&self) -> Result<Vec<MediaSession>>;

    /// The current time in the user's time zone.
    fn local_time(&self) -> LocalTime;
}

/// Processor time counted from a fixed point, summed over every
/// processor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CpuTimes {
    /// Time spent idle.
    pub idle: u64,
    /// Time spent idle or busy.
    pub total: u64,
}

/// What the media widget shows, playing or paused.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NowPlaying {
    /// Who made it. Empty when the player does not say.
    pub artist: String,
    /// What it is called.
    pub title: String,
    /// Which application it is, the one a media command goes to.
    pub session: MediaSessionId,
    /// What it is doing.
    pub playback: MediaPlayback,
    /// The commands it takes.
    pub controls: MediaControls,
}
