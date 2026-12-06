use std::time::Instant;

use crate::WindowEvent;
use crate::config::HidingBehaviour;
use crate::id::wid;

use super::*;

fn hide(window: u64, how: HidingBehaviour) -> Effect {
    Effect::Hide {
        window: wid(window),
        how,
    }
}

fn focus(window: u64) -> Effect {
    Effect::Focus {
        window: wid(window),
        move_cursor: false,
    }
}

#[test]
fn hide_report_for_a_window_we_hid_is_an_echo() {
    // Arrange
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&hide(1, HidingBehaviour::Hide), now);

    // Act / Assert
    assert!(
        ex.echo(&WindowEvent::Hidden { window: wid(1) }, None, now)
            .is_some()
    );
    assert!(
        ex.echo(&WindowEvent::Hidden { window: wid(2) }, None, now)
            .is_none()
    );
}

#[test]
fn minimize_report_for_a_window_we_minimized_is_an_echo() {
    // Arrange
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&hide(1, HidingBehaviour::Minimize), now);

    // Act / Assert
    assert!(
        ex.echo(&WindowEvent::Minimized { window: wid(1) }, None, now)
            .is_some()
    );
}

#[test]
fn hide_report_for_a_cloaked_window_comes_from_the_application() {
    // Arrange -- cloaking reports nothing by itself.
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&hide(1, HidingBehaviour::Cloak), now);

    // Act / Assert
    assert!(
        ex.echo(&WindowEvent::Hidden { window: wid(1) }, None, now)
            .is_none()
    );
}

#[test]
fn showing_a_window_whose_hide_was_reported_ends_the_hide_expectation() {
    // Arrange -- the hide was reported.
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&hide(1, HidingBehaviour::Hide), now);
    ex.echo(&WindowEvent::Hidden { window: wid(1) }, None, now);

    // Act
    ex.applied(
        &Effect::Show {
            window: wid(1),
            how: HidingBehaviour::Hide,
        },
        now,
    );

    // Assert
    let report = WindowEvent::Hidden { window: wid(1) };
    assert!(ex.echo(&report, None, now).is_none());
}

#[test]
fn restoring_a_window_we_minimized_is_an_echo_once() {
    // Arrange
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&hide(1, HidingBehaviour::Minimize), now);
    ex.applied(
        &Effect::Show {
            window: wid(1),
            how: HidingBehaviour::Minimize,
        },
        now,
    );

    // Act / Assert -- the user restoring it later is real.
    assert!(
        ex.echo(&WindowEvent::Restored { window: wid(1) }, None, now)
            .is_some()
    );
    assert!(
        ex.echo(&WindowEvent::Restored { window: wid(1) }, None, now)
            .is_none()
    );
}

#[test]
fn showing_a_window_we_did_not_minimize_expects_no_restore() {
    // Arrange
    let now = Instant::now();
    let mut ex = Expectations::default();

    // Act
    ex.applied(
        &Effect::Show {
            window: wid(1),
            how: HidingBehaviour::Minimize,
        },
        now,
    );

    // Assert
    assert!(
        ex.echo(&WindowEvent::Restored { window: wid(1) }, None, now)
            .is_none()
    );
}

#[test]
fn a_focus_report_for_a_window_that_no_longer_has_focus_is_dropped() {
    // Arrange -- the user pressed alt+l twice in quick succession, and
    // window 2 has focus by the time the report for window 1 is handled.
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&focus(1), now);
    ex.applied(&focus(2), now);
    let has_focus = Some(wid(2));

    // Act / Assert
    assert!(
        ex.echo(&WindowEvent::Focused { window: wid(1) }, has_focus, now)
            .is_some()
    );
    assert!(
        ex.echo(&WindowEvent::Focused { window: wid(2) }, has_focus, now)
            .is_none()
    );
}

#[test]
fn a_focus_report_for_the_window_that_has_focus_is_followed() {
    // Arrange -- focus went to window 1 and then window 2 an instant
    // ago, and the system has since given it back to window 1, as when
    // window 2 closes.
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&focus(1), now);
    ex.applied(&focus(2), now);

    // Act
    let echo = ex.echo(&WindowEvent::Focused { window: wid(1) }, Some(wid(1)), now);

    // Assert
    assert_eq!(echo, None);
}

#[test]
fn other_focus_reports_wait_while_a_focus_change_is_held() {
    // Arrange
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.held(&focus(2));

    // Act / Assert
    assert!(ex.is_focus_held());
    assert!(
        ex.echo(&WindowEvent::Focused { window: wid(1) }, Some(wid(1)), now)
            .is_some()
    );
    assert!(
        ex.echo(&WindowEvent::Focused { window: wid(2) }, Some(wid(2)), now)
            .is_none()
    );
}

#[test]
fn applying_the_held_focus_change_releases_it() {
    // Arrange
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.held(&focus(2));

    // Act
    ex.applied(&focus(2), now);

    // Assert
    assert!(!ex.is_focus_held());
    assert!(
        ex.echo(&WindowEvent::Focused { window: wid(3) }, Some(wid(3)), now)
            .is_none()
    );
}

#[test]
fn focus_report_for_a_window_just_hidden_that_lost_focus_is_dropped() {
    // Arrange -- the switch hid the window that had focus, and focused
    // window 2.
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&hide(1, HidingBehaviour::Cloak), now);

    // Act
    let echo = ex.echo(&WindowEvent::Focused { window: wid(1) }, Some(wid(2)), now);

    // Assert
    assert!(echo.is_some());
}

#[test]
fn a_window_just_hidden_that_has_focus_is_followed_at_once() {
    // Arrange -- the user picks the window from the taskbar right after
    // the switch hid it, with no time going by.
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&hide(1, HidingBehaviour::Cloak), now);

    // Act
    let echo = ex.echo(&WindowEvent::Focused { window: wid(1) }, Some(wid(1)), now);

    // Assert
    assert_eq!(echo, None);
}

#[test]
fn destroyed_windows_are_forgotten() {
    // Arrange
    let now = Instant::now();
    let mut ex = Expectations::default();
    ex.applied(&hide(1, HidingBehaviour::Hide), now);

    // Act
    let destroyed = ex.echo(&WindowEvent::Destroyed { window: wid(1) }, None, now);

    // Assert
    assert!(destroyed.is_none());
    assert!(
        ex.echo(&WindowEvent::Hidden { window: wid(1) }, None, now)
            .is_none()
    );
}
