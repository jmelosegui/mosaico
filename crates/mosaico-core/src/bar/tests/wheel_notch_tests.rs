//! The wheel over a bar switches workspaces as it is turned: each whole
//! notch on the turn that completes it, with nothing waiting for the
//! wheel to go quiet.

use std::time::{Duration, Instant};

use crate::Action;
use crate::action::Origin;
use crate::bar::PointerEvent;
use crate::bar::fakes::FakeRenderer;
use crate::config::BarConfig;

use super::support::{bar_on, drawn_with, showing};

fn wheel(notches: f32) -> PointerEvent {
    PointerEvent::Wheel {
        notches,
        x: 5,
        y: 5,
    }
}

#[test]
fn a_notch_switches_on_the_turn_that_completes_it() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let switch = manager.pointer(first, wheel(1.0), Instant::now());

    // Assert
    assert_eq!(switch, Some((Action::GoToWorkspace(2), Origin::Bar(0))));
}

#[test]
fn a_flick_switches_once_for_each_notch_as_it_comes() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    let now = Instant::now();

    // Act -- three notches a few milliseconds apart, each switch shown on
    // the bar before the next notch, as the daemon does.
    let mut switches = Vec::new();
    for (i, active) in [1, 2, 3].into_iter().enumerate() {
        let at = now + Duration::from_millis(5) * i as u32;
        switches.push(manager.pointer(first, wheel(1.0), at));
        manager.update(&showing(&[active, 0]));
    }

    // Assert
    let to = |n| Some((Action::GoToWorkspace(n), Origin::Bar(0)));
    assert_eq!(switches, [to(2), to(3), to(4)]);
}

#[test]
fn fractions_of_a_notch_add_up_however_slowly_they_come() {
    // Arrange -- half a notch.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    let now = Instant::now();
    let half = manager.pointer(first, wheel(0.5), now);

    // Act -- the other half, five seconds later.
    let switch = manager.pointer(first, wheel(0.5), now + Duration::from_secs(5));

    // Assert
    assert_eq!(half, None);
    assert_eq!(switch, Some((Action::GoToWorkspace(2), Origin::Bar(0))));
}
