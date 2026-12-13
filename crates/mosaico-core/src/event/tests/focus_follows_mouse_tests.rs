//! Focus follows mouse the platform's way: it turns on what the platform
//! has for it, and puts back what that changed of the user's (#283, #306).

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use crate::event::{FocusFollowsMouse, PointerFocus, PointerFocusFile, SavedFocus};
use crate::{Error, Result};

/// The user's own setting, as the fake platform describes it.
const USERS: &str = "the user's setting";

/// What the fake platform has, shared with the test.
#[derive(Debug)]
struct State {
    /// The setting as it is now: the user's, or the one `enable` made.
    setting: String,
    /// The delay focus follows the pointer with, while it does.
    following: Option<Duration>,
    /// Whether the record held the user's setting when `enable` ran.
    recorded_first: Option<bool>,
}

/// A platform that makes focus follow the pointer by changing a setting
/// of the user's, as one with a system setting for it does.
#[derive(Clone)]
struct FakePointerFocus {
    state: Rc<RefCell<State>>,
    /// The record, which `enable` looks at.
    record: PathBuf,
    /// Whether it cannot make focus follow the pointer.
    unsupported: bool,
}

impl FakePointerFocus {
    fn new(record: &Path) -> Self {
        Self {
            state: Rc::new(RefCell::new(State {
                setting: USERS.into(),
                following: None,
                recorded_first: None,
            })),
            record: record.to_path_buf(),
            unsupported: false,
        }
    }

    fn setting(&self) -> String {
        self.state.borrow().setting.clone()
    }

    fn following(&self) -> Option<Duration> {
        self.state.borrow().following
    }
}

impl PointerFocus for FakePointerFocus {
    fn save(&self) -> Result<SavedFocus> {
        Ok(SavedFocus(self.setting()))
    }

    fn enable(&self, delay: Duration) -> Result<()> {
        if self.unsupported {
            return Err(Error::Unsupported("focus following the pointer"));
        }
        let recorded = fs::read_to_string(&self.record).ok();
        let mut state = self.state.borrow_mut();
        state.recorded_first = Some(recorded.as_deref() == Some(USERS));
        state.setting = "mosaico's setting".into();
        state.following = Some(delay);
        Ok(())
    }

    fn restore(&self, saved: &SavedFocus) -> Result<()> {
        let mut state = self.state.borrow_mut();
        state.setting.clone_from(&saved.0);
        state.following = None;
        Ok(())
    }
}

/// A directory of a test's own in the temp directory, removed when the
/// test ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir()
            .join("mosaico-pointer-focus-tests")
            .join(format!("{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Self(dir)
    }

    fn record(&self) -> PathBuf {
        self.0.join("pointer-focus.json")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn turning_it_on_has_focus_follow_the_pointer_the_platforms_way() {
    // #283, #306 -- the platform makes focus follow the pointer on every
    // monitor, without the daemon having to have the keys.
    // Arrange
    let dir = TempDir::new("on");
    let platform = FakePointerFocus::new(&dir.record());
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));

    // Act
    ffm.set_enabled(true).expect("turned on");

    // Assert
    assert!(
        platform.following().is_some(),
        "focus does not follow the pointer"
    );
    assert!(ffm.is_enabled());
}

#[test]
fn the_users_setting_is_recorded_before_it_is_changed() {
    // Arrange
    let dir = TempDir::new("recorded");
    let platform = FakePointerFocus::new(&dir.record());
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));

    // Act
    ffm.set_enabled(true).expect("turned on");

    // Assert
    assert_eq!(platform.state.borrow().recorded_first, Some(true));
}

#[test]
fn turning_it_off_puts_back_the_users_setting_and_drops_the_record() {
    // Arrange
    let dir = TempDir::new("off");
    let platform = FakePointerFocus::new(&dir.record());
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));
    ffm.set_enabled(true).expect("turned on");

    // Act
    ffm.set_enabled(false).expect("turned off");

    // Assert
    assert_eq!(platform.setting(), USERS);
    assert_eq!(platform.following(), None);
    assert!(!dir.record().exists(), "the record is left behind");
    assert!(!ffm.is_enabled());
}

#[test]
fn a_daemon_that_stops_puts_back_the_users_setting() {
    // Arrange
    let dir = TempDir::new("stop");
    let platform = FakePointerFocus::new(&dir.record());
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));
    ffm.set_enabled(true).expect("turned on");

    // Act
    drop(ffm);

    // Assert
    assert_eq!(platform.setting(), USERS);
    assert!(!dir.record().exists(), "the record is left behind");
}

#[test]
fn the_next_daemon_puts_back_the_users_setting_a_dead_one_left_changed() {
    // Arrange -- a daemon recorded the user's setting, turned it on and
    // was killed.
    let dir = TempDir::new("dead");
    let platform = FakePointerFocus::new(&dir.record());
    fs::create_dir_all(&dir.0).expect("the record's directory");
    fs::write(dir.record(), USERS).expect("the record");
    {
        let mut state = platform.state.borrow_mut();
        state.setting = "mosaico's setting".into();
        state.following = Some(Duration::from_millis(150));
    }

    // Act
    let _next = FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));

    // Assert
    assert_eq!(platform.setting(), USERS);
    assert_eq!(platform.following(), None);
    assert!(!dir.record().exists(), "the record is left behind");
}

#[test]
fn a_platform_that_cannot_leaves_it_off_and_nothing_recorded() {
    // Arrange
    let dir = TempDir::new("unsupported");
    let mut platform = FakePointerFocus::new(&dir.record());
    platform.unsupported = true;
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));

    // Act
    let turned = ffm.set_enabled(true);

    // Assert
    assert!(turned.is_err());
    assert!(!ffm.is_enabled());
    assert_eq!(platform.setting(), USERS);
    assert!(!dir.record().exists(), "a record is left behind");
}
