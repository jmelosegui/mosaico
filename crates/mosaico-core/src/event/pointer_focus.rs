//! Focus following the pointer, as the platform does it, and the record
//! of what turning it on changed of the user's.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use crate::{Instance, Result};

#[cfg(doc)]
use crate::WindowEvent;

/// File name of the record inside the instance's data directory.
const FILE_NAME: &str = "pointer-focus.json";

/// What turning [`PointerFocus`] on changes that is the user's, as the
/// platform describes it, to put back when it goes off.
///
/// Opaque to the caller, who only keeps it, on disk too, and hands it back
/// to the same platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedFocus(pub String);

/// Makes focus follow the pointer: the window the pointer rests on takes
/// focus.
///
/// # Contract for platform implementations
///
/// - [`enable`](Self::enable) makes the window the pointer comes to rest
///   on, for `delay`, take focus, on any monitor, until
///   [`restore`](Self::restore). It is not brought to the front, where the
///   platform can focus a window without that.
/// - Each such focus change is reported like any other
///   ([`WindowEvent::Focused`]). The caller does not ask for it, and the
///   platform makes it whether or not the caller's process has the
///   keyboard.
/// - [`save`](Self::save) describes, before `enable`, everything `enable`
///   will change that the user may have set, and `restore` puts that back
///   and stops focus following the pointer. A platform that changes
///   nothing of the user's saves an empty description.
/// - `restore` undoes only what `enable` changed: when the user has
///   changed it since, as by turning it off in the system's own settings,
///   `restore` leaves it as they set it.
/// - What `enable` changes does not outlive the user's session, so a
///   daemon that dies before `restore` does not leave it changed for
///   good. Within the session, `restore` of the saved description puts it
///   back from another daemon too. Once the session has ended, `restore`
///   of a description saved in it changes nothing, as what `enable`
///   changed ended with it, and the user may have set their own since.
/// - A platform that cannot make focus follow the pointer fails `enable`
///   with [`Error::Unsupported`](crate::Error::Unsupported).
pub trait PointerFocus {
    /// What [`enable`](Self::enable) will change that is the user's.
    fn save(&self) -> Result<SavedFocus>;

    /// Makes focus follow the pointer, once it rests on a window for
    /// `delay`.
    fn enable(&self, delay: Duration) -> Result<()>;

    /// Puts back what `saved` describes, and stops focus following the
    /// pointer, unless the user has changed it since `enable`.
    fn restore(&self, saved: &SavedFocus) -> Result<()>;
}

/// Where the [`SavedFocus`] is kept while focus follows the pointer, so
/// the next daemon can put it back when this one dies before it does.
pub struct PointerFocusFile {
    path: PathBuf,
}

impl PointerFocusFile {
    /// The record at `path`.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The record of `instance`, in its data directory.
    pub fn for_instance(instance: &Instance) -> Self {
        Self::new(instance.data_dir().join(FILE_NAME))
    }

    /// What a daemon saved and never put back, if it did.
    pub fn load(&self) -> Option<SavedFocus> {
        fs::read_to_string(&self.path).ok().map(SavedFocus)
    }

    /// Records `saved`, and says whether it did. A failure is logged.
    pub fn save(&self, saved: &SavedFocus) -> bool {
        crate::tiler::write_record(&self.path, &saved.0)
    }

    /// Deletes the record, once what it describes is back.
    pub fn delete(&self) {
        let _ = fs::remove_file(&self.path);
    }
}
