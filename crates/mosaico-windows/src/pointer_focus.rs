//! Focus following the pointer the system's way: active window tracking.
//!
//! Windows gives focus to the window the pointer rests on itself once
//! `SPI_SETACTIVEWINDOWTRACKING` is on, after `SPI_SETACTIVEWNDTRKTIMEOUT`
//! milliseconds, and brings it to the front only with
//! `SPI_SETACTIVEWNDTRKZORDER`. The system makes the change, so the
//! foreground lock that refuses `SetForegroundWindow` to a process the
//! user is not typing in does not apply, and it is reported as any
//! foreground change. Each is set without `SPIF_UPDATEINIFILE`, so it
//! lasts until the user logs off and is never written to their profile.

use std::ffi::c_void;
use std::time::Duration;

use mosaico_core::event::{PointerFocus, SavedFocus};
use mosaico_core::{Error, Result};
use serde_json::{Value, json};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETACTIVEWINDOWTRACKING, SPI_GETACTIVEWNDTRKTIMEOUT, SPI_GETACTIVEWNDTRKZORDER,
    SPI_SETACTIVEWINDOWTRACKING, SPI_SETACTIVEWNDTRKTIMEOUT, SPI_SETACTIVEWNDTRKZORDER,
    SYSTEM_PARAMETERS_INFO_ACTION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

use crate::boot::boot_id;

/// The three settings of active window tracking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tracking {
    on: bool,
    raises: bool,
    delay_ms: u32,
}

/// The user's tracking, and the boot of the system it was saved in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Saved {
    tracking: Tracking,
    /// [`boot_id`] when it was saved, `None` when it could not be read.
    boot: Option<u64>,
}

impl Saved {
    /// The user's tracking now, in this boot.
    fn now() -> Result<Self> {
        let tracking = Tracking {
            on: get(SPI_GETACTIVEWINDOWTRACKING)? != 0,
            raises: get(SPI_GETACTIVEWNDTRKZORDER)? != 0,
            delay_ms: get(SPI_GETACTIVEWNDTRKTIMEOUT)?,
        };
        Ok(Self {
            tracking,
            boot: boot_id(),
        })
    }

    /// As kept in a [`SavedFocus`].
    fn to_saved(self) -> SavedFocus {
        let Tracking {
            on,
            raises,
            delay_ms,
        } = self.tracking;
        let value = json!({ "on": on, "raises": raises, "delay_ms": delay_ms, "boot": self.boot });
        SavedFocus(value.to_string())
    }

    /// Read back from a [`SavedFocus`], `None` when it is not one. One
    /// without a boot reads as saved in an unknown one.
    fn from_saved(saved: &SavedFocus) -> Option<Self> {
        let value: Value = serde_json::from_str(&saved.0).ok()?;
        let tracking = Tracking {
            on: value.get("on")?.as_bool()?,
            raises: value.get("raises")?.as_bool()?,
            delay_ms: u32::try_from(value.get("delay_ms")?.as_u64()?).ok()?,
        };
        let boot = value.get("boot").and_then(Value::as_u64);
        Some(Self { tracking, boot })
    }

    /// The tracking to put back during the boot `now`, with the system's
    /// tracking `current`: none when it was saved in another boot, since
    /// what was changed then ended with it. Otherwise each part mosaico
    /// changed is put back, unless the user changed it since: tracking
    /// they turned off stays off, and raising they turned on stays on.
    /// The delay has no setting of its own for the user to change, so it
    /// is always put back.
    fn to_restore(self, now: Option<u64>, current: Tracking) -> Option<Tracking> {
        if matches!((self.boot, now), (Some(then), Some(now)) if then != now) {
            return None;
        }
        Some(Tracking {
            on: if current.on { self.tracking.on } else { false },
            raises: if current.raises {
                true
            } else {
                self.tracking.raises
            },
            delay_ms: self.tracking.delay_ms,
        })
    }
}

/// Focus following the pointer through active window tracking.
pub struct WindowsPointerFocus;

impl PointerFocus for WindowsPointerFocus {
    fn save(&self) -> Result<SavedFocus> {
        Ok(Saved::now()?.to_saved())
    }

    fn enable(&self, delay: Duration) -> Result<()> {
        let delay_ms = u32::try_from(delay.as_millis()).unwrap_or(u32::MAX);
        apply(Tracking {
            on: true,
            raises: false,
            delay_ms,
        })
    }

    fn restore(&self, saved: &SavedFocus) -> Result<()> {
        let saved = Saved::from_saved(saved).ok_or_else(|| {
            Error::platform(
                "put back active window tracking",
                "the saved setting is not one",
            )
        })?;
        let current = Saved::now()?.tracking;
        match saved.to_restore(boot_id(), current) {
            Some(tracking) => apply(tracking),
            None => Ok(()),
        }
    }
}

/// Sets all three, the delay and the raising before tracking itself, so
/// tracking never runs with a mix of the old and new settings.
fn apply(tracking: Tracking) -> Result<()> {
    set(SPI_SETACTIVEWNDTRKTIMEOUT, tracking.delay_ms)?;
    set(SPI_SETACTIVEWNDTRKZORDER, u32::from(tracking.raises))?;
    set(SPI_SETACTIVEWINDOWTRACKING, u32::from(tracking.on))
}

/// Reads a setting that `SystemParametersInfoW` writes as a 32-bit value
/// through `pvParam`: a `BOOL` or a `DWORD`.
fn get(action: SYSTEM_PARAMETERS_INFO_ACTION) -> Result<u32> {
    let mut value = 0u32;
    // SAFETY: SystemParametersInfoW writes 32 bits into `value`, which
    // outlives the call, and changes no setting.
    unsafe {
        SystemParametersInfoW(
            action,
            0,
            Some((&raw mut value).cast::<c_void>()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| Error::platform("read active window tracking", e))?;
    Ok(value)
}

/// Changes a setting that `SystemParametersInfoW` takes as the value of
/// `pvParam` itself, for this session only.
fn set(action: SYSTEM_PARAMETERS_INFO_ACTION, value: u32) -> Result<()> {
    // These settings pass the value in the pointer argument, not through
    // it, as the system documents for each of them.
    let param = value as usize as *mut c_void;
    // SAFETY: the system reads the value out of the pointer argument and
    // never dereferences it. No flag writes it to the user's profile.
    unsafe {
        SystemParametersInfoW(
            action,
            0,
            Some(param),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| Error::platform("set active window tracking", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_setting_reads_back_the_same() {
        // Arrange
        let saved = Saved {
            tracking: Tracking {
                on: false,
                raises: true,
                delay_ms: 250,
            },
            boot: Some(7),
        };

        // Act / Assert
        assert_eq!(Saved::from_saved(&saved.to_saved()), Some(saved));
    }

    #[test]
    fn a_setting_saved_before_the_system_restarted_is_not_put_back() {
        // Arrange -- tracking changed in boot 7 ended with it, and the
        // user may have set their own since.
        let saved = Saved {
            tracking: Tracking {
                on: false,
                raises: false,
                delay_ms: 0,
            },
            boot: Some(7),
        };

        // Act / Assert
        assert_eq!(saved.to_restore(Some(8), MOSAICOS), None);
        assert_eq!(saved.to_restore(Some(7), MOSAICOS), Some(saved.tracking));
    }

    /// Tracking as mosaico turns it on.
    const MOSAICOS: Tracking = Tracking {
        on: true,
        raises: false,
        delay_ms: 150,
    };

    /// The user's tracking, off, saved in boot 7.
    const USERS: Saved = Saved {
        tracking: Tracking {
            on: false,
            raises: false,
            delay_ms: 0,
        },
        boot: Some(7),
    };

    #[test]
    fn tracking_as_mosaico_left_it_is_put_back() {
        // Act / Assert
        assert_eq!(USERS.to_restore(Some(7), MOSAICOS), Some(USERS.tracking));
    }

    /// The user's own tracking, on, raising windows after 400 ms, saved in
    /// boot 7.
    const USERS_OWN: Saved = Saved {
        tracking: Tracking {
            on: true,
            raises: true,
            delay_ms: 400,
        },
        boot: Some(7),
    };

    #[test]
    fn tracking_the_user_turned_off_since_stays_off_and_the_rest_is_put_back() {
        // Arrange -- the user turned it off in the system's settings.
        let current = Tracking {
            on: false,
            ..MOSAICOS
        };

        // Act
        let restored = USERS_OWN.to_restore(Some(7), current);

        // Assert -- the delay and the raising mosaico set are theirs again.
        let expected = Tracking {
            on: false,
            ..USERS_OWN.tracking
        };
        assert_eq!(restored, Some(expected));
    }

    #[test]
    fn raising_the_user_turned_on_since_stays_on_and_the_rest_is_put_back() {
        // Arrange
        let current = Tracking {
            raises: true,
            ..MOSAICOS
        };

        // Act
        let restored = USERS.to_restore(Some(7), current);

        // Assert
        let expected = Tracking {
            raises: true,
            ..USERS.tracking
        };
        assert_eq!(restored, Some(expected));
    }

    #[test]
    fn a_saved_setting_that_is_not_one_reads_as_none() {
        // Act / Assert
        assert_eq!(Saved::from_saved(&SavedFocus("{}".into())), None);
        assert_eq!(Saved::from_saved(&SavedFocus(String::new())), None);
    }

    #[test]
    fn the_setting_can_be_read() {
        // Act / Assert -- it is only read.
        assert!(WindowsPointerFocus.save().is_ok());
    }
}
