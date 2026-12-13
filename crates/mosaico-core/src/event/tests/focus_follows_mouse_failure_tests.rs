//! Focus follows mouse when the platform or the record fails: the user's
//! setting is never lost, and what could not be put back is tried again.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use crate::event::{FocusFollowsMouse, PointerFocus, PointerFocusFile, SavedFocus};
use crate::{Error, Result};

/// The user's own setting, as the fake platform describes it.
const USERS: &str = "the user's setting";

/// What the fake platform has, and how it fails, shared with the test.
#[derive(Debug)]
struct State {
    /// The setting as it is now.
    setting: String,
    /// Whether `enable` changes part of the setting, then fails.
    enable_fails: bool,
    /// Whether `restore` fails.
    restore_fails: bool,
}

/// A platform that makes focus follow the pointer by changing a setting
/// of the user's, and fails as the test asks.
#[derive(Clone)]
struct FailingPointerFocus(Rc<RefCell<State>>);

impl FailingPointerFocus {
    fn new() -> Self {
        Self(Rc::new(RefCell::new(State {
            setting: USERS.into(),
            enable_fails: false,
            restore_fails: false,
        })))
    }

    fn setting(&self) -> String {
        self.0.borrow().setting.clone()
    }

    fn set_setting(&self, setting: &str) {
        self.0.borrow_mut().setting = setting.into();
    }

    fn enable_fails(&self, fails: bool) {
        self.0.borrow_mut().enable_fails = fails;
    }

    fn restore_fails(&self, fails: bool) {
        self.0.borrow_mut().restore_fails = fails;
    }
}

impl PointerFocus for FailingPointerFocus {
    fn save(&self) -> Result<SavedFocus> {
        Ok(SavedFocus(self.setting()))
    }

    fn enable(&self, _delay: Duration) -> Result<()> {
        let mut state = self.0.borrow_mut();
        if state.enable_fails {
            state.setting = "half of mosaico's setting".into();
            return Err(Error::platform("turn it on", "it failed half way"));
        }
        state.setting = "mosaico's setting".into();
        Ok(())
    }

    fn restore(&self, saved: &SavedFocus) -> Result<()> {
        let mut state = self.0.borrow_mut();
        if state.restore_fails {
            return Err(Error::platform("put it back", "it failed"));
        }
        state.setting.clone_from(&saved.0);
        Ok(())
    }
}

/// A directory of a test's own in the temp directory, removed when the
/// test ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir()
            .join("mosaico-pointer-focus-failure-tests")
            .join(format!("{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the test's directory");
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
fn a_record_that_cannot_be_written_leaves_the_users_setting_alone() {
    // Arrange -- the record's directory is a file, so the record cannot
    // be written.
    let dir = TempDir::new("unwritable");
    let blocked = dir.0.join("blocked");
    fs::write(&blocked, "").expect("a file in the way");
    let record = PointerFocusFile::new(blocked.join("pointer-focus.json"));
    let platform = FailingPointerFocus::new();
    let mut ffm = FocusFollowsMouse::new(platform.clone(), Some(record));

    // Act
    let turned = ffm.set_enabled(true);

    // Assert -- a daemon that died now could not put it back, so nothing
    // is changed.
    assert!(turned.is_err());
    assert!(!ffm.is_enabled());
    assert_eq!(platform.setting(), USERS);
}

#[test]
fn a_failed_turn_on_that_cannot_be_undone_keeps_the_record() {
    // Arrange
    let dir = TempDir::new("undo");
    let platform = FailingPointerFocus::new();
    platform.enable_fails(true);
    platform.restore_fails(true);
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));

    // Act
    let turned = ffm.set_enabled(true);

    // Assert -- the user's setting is still on record for the next try.
    assert!(turned.is_err());
    assert_eq!(
        fs::read_to_string(dir.record()).ok().as_deref(),
        Some(USERS)
    );
}

#[test]
fn a_failed_turn_on_that_cannot_be_undone_is_undone_when_the_daemon_stops() {
    // Arrange
    let dir = TempDir::new("undo-stop");
    let platform = FailingPointerFocus::new();
    platform.enable_fails(true);
    platform.restore_fails(true);
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));
    let _ = ffm.set_enabled(true);
    platform.restore_fails(false);

    // Act
    drop(ffm);

    // Assert
    assert_eq!(platform.setting(), USERS);
    assert!(!dir.record().exists(), "the record is left behind");
}

#[test]
fn a_failed_turn_off_is_tried_again_by_the_next_turn_off() {
    // Arrange
    let dir = TempDir::new("off-again");
    let platform = FailingPointerFocus::new();
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));
    ffm.set_enabled(true).expect("turned on");
    platform.restore_fails(true);
    assert!(ffm.set_enabled(false).is_err());
    platform.restore_fails(false);

    // Act
    ffm.set_enabled(false).expect("turned off");

    // Assert
    assert_eq!(platform.setting(), USERS);
    assert!(!dir.record().exists(), "the record is left behind");
}

#[test]
fn a_failed_turn_off_is_tried_again_when_the_daemon_stops() {
    // Arrange
    let dir = TempDir::new("off-stop");
    let platform = FailingPointerFocus::new();
    let mut ffm =
        FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));
    ffm.set_enabled(true).expect("turned on");
    platform.restore_fails(true);
    assert!(ffm.set_enabled(false).is_err());
    platform.restore_fails(false);

    // Act
    drop(ffm);

    // Assert
    assert_eq!(platform.setting(), USERS);
    assert!(!dir.record().exists(), "the record is left behind");
}

#[test]
fn what_a_dead_daemon_left_and_could_not_be_put_back_at_start_is_when_the_daemon_stops() {
    // Arrange -- a daemon recorded the user's setting, turned it on and
    // was killed, and the next one cannot put it back as it starts.
    let dir = TempDir::new("dead-stop");
    fs::write(dir.record(), USERS).expect("the record");
    let platform = FailingPointerFocus::new();
    platform.set_setting("mosaico's setting");
    platform.restore_fails(true);
    let ffm = FocusFollowsMouse::new(platform.clone(), Some(PointerFocusFile::new(dir.record())));
    platform.restore_fails(false);

    // Act
    drop(ffm);

    // Assert
    assert_eq!(platform.setting(), USERS);
    assert!(!dir.record().exists(), "the record is left behind");
}
