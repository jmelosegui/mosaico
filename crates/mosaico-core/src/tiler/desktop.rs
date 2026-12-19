use crate::{MinSize, MonitorId, Rect, WindowId};

use super::WindowIdentity;

#[path = "desktop_display.rs"]
mod display;

pub use display::Display;

/// Read-only view of the desktop the tiler decides against.
///
/// The tiler never changes the desktop itself: every change it wants is
/// returned as an [`Effect`](super::Effect). This trait is the only way
/// it learns about the current state, which is what lets tests drive the
/// tiler against a fake desktop.
///
/// # Contract for platform implementations
///
/// - Every method is a query. None may change a window, the cursor or
///   anything else the user can see.
/// - Answers describe the desktop right now. The tiler accounts for its
///   own effects that have not been applied yet, so a platform must not
///   try to predict them. A change posted as
///   [`posts_behind`](crate::frames::FrameControl::posts_behind) says may
///   not show until the window gets to it, so the tiler must not read it
///   back as done.
/// - A window that no longer exists answers like an invisible one:
///   `is_visible` false, `rect`, `owner`, `identity` and `facts` `None`.
///   Its `monitor_of` may be an id that is in no [`Display`] list.
pub trait Desktop {
    /// Whether the window is shown. A window that is only hidden by the
    /// system's own desktop switching still counts as shown.
    fn is_visible(&self, window: WindowId) -> bool;

    /// Whether the window is minimized.
    fn is_minimized(&self, window: WindowId) -> bool;

    /// Whether the window is maximized.
    fn is_maximized(&self, window: WindowId) -> bool;

    /// The window's visible bounds, as the user sees them.
    fn rect(&self, window: WindowId) -> Option<Rect>;

    /// The window that owns this one, as a window owns its dialogs and
    /// property sheets: an owned window stays in front of its owner and
    /// goes away with it.
    ///
    /// The direct owner only, not the owner's own owner in turn. `None`
    /// for a window nothing owns, and from a platform without owned
    /// windows. The tiler counts focus the system gives an owned window as
    /// focus on its owner: the border goes to the owner, and when that is
    /// the window the tiler gave focus, neither a drag going on nor the
    /// pointer it holds ends for it.
    fn owner(&self, window: WindowId) -> Option<WindowId>;

    /// Who the window belongs to: what tells it apart from a later
    /// window that is given the same id.
    fn identity(&self, window: WindowId) -> Option<WindowIdentity>;

    /// Session id of the monitor the window is on.
    ///
    /// For a window that exists, one of the ids in the latest [`Display`]
    /// list: the monitor that holds the largest part of the window, the
    /// one a minimized window will be restored to, or the primary monitor
    /// for a window that is on none. A window that no longer exists may
    /// report an id that is in no list.
    fn monitor_of(&self, window: WindowId) -> MonitorId;

    /// Pointer position in desktop coordinates, if it can be read.
    fn cursor(&self) -> Option<(i32, i32)>;

    /// Session id of the monitor a point in desktop coordinates is on,
    /// taskbars and other panels included, or of the monitor nearest it
    /// when it is on none, or `None` when the platform cannot tell. Like
    /// [`monitor_of`](Self::monitor_of), right after a display change, before
    /// the tiler has the new [`Display`] list, it may be an id in no list it
    /// has seen.
    fn monitor_at(&self, x: i32, y: i32) -> Option<MonitorId>;

    /// Whether the window is the desktop itself, the one that takes the
    /// keys when [`WindowControl::focus_desktop`](super::WindowControl::focus_desktop)
    /// gives them to no application window, and reports taking focus as
    /// any window does.
    fn is_desktop(&self, window: WindowId) -> bool;

    /// The window that has keyboard focus now, as the system sees it at
    /// the time of the call, or `None` when no window has it or it cannot
    /// be told. A report of a focus change is checked against it, so a
    /// report the platform still has queued may name a window that no
    /// longer has focus.
    fn focused(&self) -> Option<WindowId>;

    /// The windows on screen, managed or not, in any order: shown, not
    /// minimized, not kept out of view by the system or the tiler's hiding,
    /// and none of the desktop itself, the shell's surfaces such as a
    /// taskbar, windows the pointer goes through or those the daemon draws.
    /// Asked on every refresh of the bars, so it answers at once. A
    /// platform that cannot list them returns none, and its bars then take
    /// the pointer over a maximized window too.
    fn windows_on_screen(&self) -> Vec<WindowId>;

    /// What the tiler needs to judge whether to manage the window.
    ///
    /// Returns `None` when the platform rules the window out on its own:
    /// it is not an application window (tool windows, owned dialogs,
    /// shell surfaces), the system is keeping it out of view, or the
    /// platform cannot position it. Visibility is not part of this
    /// check, so a window that exists but has not been shown yet can
    /// still be judged.
    fn candidate(&self, window: WindowId) -> Option<WindowFacts>;

    /// What the rules match against, for a window the tiler hid itself.
    ///
    /// [`candidate`](Self::candidate) may rule such a window out for
    /// being out of view, which is the tiler's own doing, so the tiler
    /// asks this instead when it judges a window it hid, for example
    /// when the rules change. Describe the window the way `candidate`
    /// does once it is in view, but do not rule it out for being out of
    /// view, nor for being out of reach: the tiler only hides windows it
    /// took in, and it could position them then. `None` only when the
    /// window no longer exists or is no longer an application window.
    fn facts(&self, window: WindowId) -> Option<WindowFacts>;

    /// Whether windows may be animated on this desktop: the user allows
    /// animations in the system's settings, and the session is not a
    /// remote one, where every frame would travel over the network.
    ///
    /// Read each time it is asked, so a change of the setting applies to
    /// the next transition. A platform without such a setting answers
    /// `true`, which is the default.
    fn animations_allowed(&self) -> bool {
        true
    }

    /// Whether a change made to the window now is posted behind what was
    /// posted to it, as [`posts_behind`](crate::frames::FrameControl::posts_behind)
    /// says. The tiling manager answers this for the tiler from the
    /// platform's window control, so a platform keeps the default, `false`.
    fn changes_posted(&self, window: WindowId) -> bool {
        let _ = window;
        false
    }

    /// Whether a placement the tiler made of the window has yet to land:
    /// still held back, moving the window through frames, or posted and
    /// not reported got to. Where the window is now then says nothing of
    /// where it is going. The tiling manager answers this for the tiler
    /// from what it applied, so a platform keeps the default, `false`.
    fn placement_on_its_way(&self, window: WindowId) -> bool {
        let _ = window;
        false
    }

    /// The smallest size the window's application lets it have, in the
    /// units of [`rect`](Self::rect) (visible bounds, no invisible frame),
    /// or `None` for a window with no minimum of its own or one the
    /// platform cannot read it for. A side of 0 is no minimum that way,
    /// and what the system gives every window is not one.
    ///
    /// The tiler keeps windows this big where the area has room for them
    /// all, and does not resize an edge past it. It asks once per window,
    /// and again for all on a retile, so the answer must not wait long on
    /// an application that does not respond.
    fn min_size(&self, _window: WindowId) -> Option<MinSize> {
        None
    }
}

/// Properties the window rules match against.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WindowFacts {
    /// Window class or the platform's nearest equivalent.
    pub class: String,
    /// Window title.
    pub title: String,
    /// Full path of the executable that owns the window, or empty.
    pub path: String,
    /// Whether the window has a title bar. Windows without one are only
    /// managed when a rule asks for it.
    pub has_caption: bool,
}
