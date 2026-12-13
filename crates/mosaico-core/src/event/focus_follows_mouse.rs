//! Focus follows mouse: the window the pointer rests on takes focus, the
//! platform's way.

use std::io;
use std::time::Duration;

use crate::{Error, Result};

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
/// leaves the record, and the next one puts it back as it starts. What
/// cannot be put back is tried again on the next turn off, and when this
/// is dropped, and stays on record until it is.
pub struct FocusFollowsMouse {
    focus: Box<dyn PointerFocus>,
    record: Option<PointerFocusFile>,
    /// Whether it is on.
    on: bool,
    /// The user's setting, while what the platform has may not be it.
    to_put_back: Option<SavedFocus>,
}

impl FocusFollowsMouse {
    /// Focus follows mouse through the platform's `focus`, keeping what
    /// turning it on changes of the user's in `record`. It starts off,
    /// with what a daemon that died with it on left changed put back.
    pub fn new(focus: impl PointerFocus + 'static, record: Option<PointerFocusFile>) -> Self {
        let mut ffm = Self {
            focus: Box::new(focus),
            record,
            on: false,
            to_put_back: None,
        };
        ffm.to_put_back = ffm.record.as_ref().and_then(PointerFocusFile::load);
        if ffm.to_put_back.is_some() {
            match ffm.put_back() {
                Ok(()) => crate::log_info!("put back the focus setting a previous daemon changed"),
                Err(e) => crate::log_warn!(
                    "could not put back the focus setting a previous daemon changed: {e}"
                ),
            }
        }
        ffm
    }

    /// Whether it is on.
    pub fn is_enabled(&self) -> bool {
        self.on
    }

    /// Turns it on or off.
    ///
    /// Fails when the user's setting cannot be recorded or the platform
    /// cannot make focus follow the pointer, which leaves it off, or when
    /// what it changed cannot be put back, which is tried again later.
    pub fn set_enabled(&mut self, enabled: bool) -> Result<()> {
        match (enabled, self.on) {
            (true, false) => self.enable(),
            (true, true) => Ok(()),
            (false, _) => {
                self.on = false;
                self.put_back()
            }
        }
    }

    fn enable(&mut self) -> Result<()> {
        // What is still to be put back is the user's own setting: what the
        // platform has now is not.
        let saved = match &self.to_put_back {
            Some(saved) => saved.clone(),
            None => self.focus.save()?,
        };
        if let Some(record) = &self.record
            && !record.save(&saved)
        {
            // A daemon that died with it on could not put it back.
            let why = io::Error::other("the user's focus setting could not be recorded");
            return Err(Error::Io(why));
        }
        self.to_put_back = Some(saved);
        if let Err(e) = self.focus.enable(FOCUS_DELAY) {
            // Whatever part of it was made is undone, now or later.
            if let Err(undo) = self.put_back() {
                crate::log_warn!("could not undo turning focus-follows-mouse on: {undo}");
            }
            return Err(e);
        }
        self.on = true;
        Ok(())
    }

    /// Puts back the user's setting, if anything is to be, and drops the
    /// record once it is.
    fn put_back(&mut self) -> Result<()> {
        let Some(saved) = &self.to_put_back else {
            return Ok(());
        };
        self.focus.restore(saved)?;
        self.to_put_back = None;
        if let Some(record) = &self.record {
            record.delete();
        }
        Ok(())
    }
}

/// Dropping it turns it off, putting back what it changed.
impl Drop for FocusFollowsMouse {
    fn drop(&mut self) {
        if let Err(e) = self.put_back() {
            crate::log_warn!("could not put back the focus setting: {e}");
        }
    }
}
