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
