//! Focus follows mouse: the window the pointer rests on takes focus, the
//! platform's way.

use std::time::Duration;

use crate::Result;

use super::{PointerFocus, PointerFocusFile, SavedFocus};

#[cfg(doc)]
use crate::WindowEvent;

/// How long the pointer rests on a window before it takes focus.
pub const FOCUS_DELAY: Duration = Duration::from_millis(150);

/// Focus follows mouse, through the platform's [`PointerFocus`].
///
/// While it is on, the platform gives focus to the window the pointer
/// rests on and reports it like any other focus change
/// ([`WindowEvent::Focused`]), which the tiler follows. What turning it
/// on changes of the user's is recorded before it changes, and put back
/// when it goes off or this is dropped. A daemon that dies with it on
/// leaves the record, and the next one puts it back as it starts.
pub struct FocusFollowsMouse {
    focus: Box<dyn PointerFocus>,
    record: Option<PointerFocusFile>,
    /// What turning it on changed of the user's, while it is on.
    saved: Option<SavedFocus>,
}

impl FocusFollowsMouse {
    /// Focus follows mouse through the platform's `focus`, keeping what
    /// turning it on changes of the user's in `record`. It starts off,
    /// with what a daemon that died with it on left changed put back.
    pub fn new(focus: impl PointerFocus + 'static, record: Option<PointerFocusFile>) -> Self {
        let ffm = Self {
            focus: Box::new(focus),
            record,
            saved: None,
        };
        if let Some(saved) = ffm.recorded() {
            match ffm.focus.restore(&saved) {
                Ok(()) => {
                    crate::log_info!("put back the focus setting a previous daemon changed");
                    ffm.delete_record();
                }
                Err(e) => crate::log_warn!(
                    "could not put back the focus setting a previous daemon changed: {e}"
                ),
            }
        }
        ffm
    }

    /// Whether it is on.
    pub fn is_enabled(&self) -> bool {
        self.saved.is_some()
    }

    /// Turns it on or off.
    ///
    /// Fails when the platform cannot make focus follow the pointer, which
    /// leaves it off, or cannot put back what it changed, which leaves the
    /// record for the next daemon to try.
    pub fn set_enabled(&mut self, enabled: bool) -> Result<()> {
        match (enabled, self.is_enabled()) {
            (true, false) => self.enable(),
            (false, true) => self.disable(),
            _ => Ok(()),
        }
    }

    fn enable(&mut self) -> Result<()> {
        // A record a previous daemon left, and that could not be put back,
        // still holds the user's own setting: what the platform has now is
        // that daemon's.
        let saved = match self.recorded() {
            Some(saved) => saved,
            None => self.focus.save()?,
        };
        if let Some(record) = &self.record {
            record.save(&saved);
        }
        if let Err(e) = self.focus.enable(FOCUS_DELAY) {
            // Whatever part of it was made is undone.
            let _ = self.focus.restore(&saved);
            self.delete_record();
            return Err(e);
        }
        self.saved = Some(saved);
        Ok(())
    }

    fn disable(&mut self) -> Result<()> {
        let Some(saved) = self.saved.take() else {
            return Ok(());
        };
        self.focus.restore(&saved)?;
        self.delete_record();
        Ok(())
    }

    fn recorded(&self) -> Option<SavedFocus> {
        self.record.as_ref().and_then(PointerFocusFile::load)
    }

    fn delete_record(&self) {
        if let Some(record) = &self.record {
            record.delete();
        }
    }
}

/// Dropping it turns it off, putting back what it changed.
impl Drop for FocusFollowsMouse {
    fn drop(&mut self) {
        if let Err(e) = self.disable() {
            crate::log_warn!("could not put back the focus setting: {e}");
        }
    }
}
