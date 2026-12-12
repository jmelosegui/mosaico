//! The record of the workspaces, and what the next tiler does with it
//! (#295).

use std::time::Instant;

use crate::id::wid;
use crate::tiler::tests::{Harness, displays};
use crate::tiler::{Session, Settings, Tiler};
use crate::{Action, LayoutKind, WindowEvent, WindowId};

/// The record of `h`'s workspaces, written in `boot`.
pub(super) fn record(h: &Harness, boot: Option<u64>) -> Session {
    let desktop = &h.desktop;
    use crate::tiler::Desktop;
    Session::new(boot, h.tiler.session_monitors(), |w| desktop.identity(w))
}

/// Shows every window again, as a daemon that stops cleanly does.
fn reveal_all(h: &mut Harness) {
    for window in h.desktop.windows.values_mut() {
        window.cloaked = false;
    }
}

/// A tiler started on `monitors` monitors of `h`'s desktop, once the
/// daemon before it stopped, with the record `session`.
pub(super) fn resume(h: &mut Harness, monitors: usize, session: &Session) -> Tiler {
    reveal_all(h);
    let windows: Vec<WindowId> = h.desktop.windows.keys().copied().collect();
    let settings = Settings::with_gap(8);
    let displays = displays(monitors);
    let now = Instant::now();
    Tiler::resume(
        settings,
        &displays,
        &windows,
        &h.desktop,
        now,
        Some(session),
    )
    .0
}

pub(super) fn windows_of(tiler: &Tiler, mon: usize, ws: usize) -> Vec<u64> {
    let ws = &tiler.monitors()[mon].workspaces()[ws];
    ws.windows().iter().map(|w| w.raw()).collect()
}

/// Windows 1 and 2 on the first monitor; window 2 sent to workspace 3,
/// which stays on screen.
fn sent_to_third() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 0), (3, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.action(Action::SendToWorkspace(3));
    h
}

#[test]
fn the_record_reads_back_as_it_was_written() {
    // Arrange
    let mut h = sent_to_third();
    h.action(Action::CycleLayout);
    h.action(Action::ToggleMonocle);
    let written = record(&h, Some(7));

    // Act
    let read = Session::from_text(&written.to_text()).expect("a record");

    // Assert
    assert_eq!(read, written);
}

#[test]
fn only_a_layout_the_user_picked_is_recorded() {
    // Arrange
    let mut h = sent_to_third();

    // Act
    h.action(Action::CycleLayout);

    // Assert -- the configured layout of workspace 1 is left for the
    // configuration to say at the next start.
    let monitors = h.tiler.session_monitors();
    let first = &monitors[0];
    let picked = first.workspaces.iter().find(|ws| ws.index == 2);
    assert_eq!(
        picked.and_then(|ws| ws.layout),
        Some(LayoutKind::VerticalStack)
    );
    let left = first.workspaces.iter().find(|ws| ws.index == 0);
    assert_eq!(left.and_then(|ws| ws.layout), None);
}

#[test]
fn a_record_from_another_boot_is_told_apart() {
    // Arrange
    let h = sent_to_third();
    let session = record(&h, Some(7));

    // Act and assert -- an unknown boot trusts the identities alone.
    assert!(session.is_from_another_boot(Some(8)));
    assert!(!session.is_from_another_boot(Some(7)));
    assert!(!session.is_from_another_boot(None));
    assert!(!record(&h, None).is_from_another_boot(Some(8)));
}

#[test]
fn a_window_whose_id_another_process_now_has_is_tiled_as_a_new_one() {
    // Arrange -- window 2 is on workspace 3, out of view, then closes,
    // and another process gets its id.
    let mut h = sent_to_third();
    h.action(Action::GoToWorkspace(1));
    let session = record(&h, None);
    h.desktop
        .windows
        .get_mut(&wid(2))
        .expect("window 2")
        .process = 4242;

    // Act
    let tiler = resume(&mut h, 2, &session);

    // Assert -- it is not put on workspace 3, but on the one on screen.
    assert_eq!(windows_of(&tiler, 0, 2), Vec::<u64>::new());
    assert_eq!(windows_of(&tiler, 0, 0), vec![1, 2]);
}

#[test]
fn the_windows_of_a_monitor_no_longer_connected_go_where_they_are() {
    // Arrange -- window 3 is on workspace 2 of the second monitor.
    let mut h = Harness::new(2, &[(1, 0), (3, 1)]);
    h.event(WindowEvent::Focused { window: wid(3) });
    h.action(Action::SendToWorkspace(2));
    let session = record(&h, None);
    h.desktop.monitors = 1;
    h.desktop
        .windows
        .get_mut(&wid(3))
        .expect("window 3")
        .monitor = 0;

    // Act -- the next daemon starts with the first monitor only.
    let tiler = resume(&mut h, 1, &session);

    // Assert
    assert_eq!(windows_of(&tiler, 0, 0), vec![1, 3]);
}

#[test]
fn monocle_comes_back_only_with_its_window() {
    // Arrange -- workspace 3 is in monocle with window 2, which then
    // closes.
    let mut h = sent_to_third();
    h.action(Action::ToggleMonocle);
    let session = record(&h, None);
    h.desktop.windows.remove(&wid(2));

    // Act
    let tiler = resume(&mut h, 2, &session);

    // Assert
    let ws = &tiler.monitors()[0].workspaces()[2];
    assert!(!ws.monocle());
    assert_eq!(ws.monocle_window(), None);
}

#[test]
fn a_window_on_a_workspace_out_of_view_is_hidden() {
    // Arrange -- the first monitor shows workspace 1 again.
    let mut h = sent_to_third();
    h.action(Action::GoToWorkspace(1));
    let session = record(&h, None);
    reveal_all(&mut h);

    // Act
    let windows: Vec<WindowId> = h.desktop.windows.keys().copied().collect();
    let (_, effects) = Tiler::resume(
        Settings::with_gap(8),
        &displays(2),
        &windows,
        &h.desktop,
        Instant::now(),
        Some(&session),
    );

    // Assert
    let hidden: Vec<WindowId> = effects
        .iter()
        .filter_map(|e| match *e {
            crate::tiler::Effect::Hide { window, .. } => Some(window),
            _ => None,
        })
        .collect();
    assert_eq!(hidden, vec![wid(2)]);
}

/// What a tiler started on `monitors` monitors of `h`'s desktop with
/// `settings` and the record `session` does first.
fn resume_effects(
    h: &mut Harness,
    monitors: usize,
    settings: Settings,
    session: &Session,
) -> (Tiler, Vec<crate::tiler::Effect>) {
    reveal_all(h);
    let windows: Vec<WindowId> = h.desktop.windows.keys().copied().collect();
    let displays = displays(monitors);
    Tiler::resume(
        settings,
        &displays,
        &windows,
        &h.desktop,
        Instant::now(),
        Some(session),
    )
}

#[test]
fn focus_goes_to_the_monocle_window_that_came_back() {
    // Arrange -- workspace 1 is in monocle with window 2.
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.action(Action::ToggleMonocle);
    let session = record(&h, None);

    // Act
    let (tiler, _) = resume_effects(&mut h, 1, Settings::with_gap(8), &session);

    // Assert -- focus used to go to window 1, the first tile, which came
    // up in front of the monocle window.
    assert_eq!(tiler.focused_window(), Some(wid(2)));
}

#[test]
fn the_desktop_takes_focus_when_the_workspace_on_screen_is_empty() {
    // Arrange -- window 1 is on workspace 2, and workspace 1 is on screen;
    // the stop showed window 1 again, and the system focused it.
    let mut h = Harness::new(1, &[(1, 0)]);
    h.action(Action::SendToWorkspace(2));
    h.action(Action::GoToWorkspace(1));
    let session = record(&h, None);
    h.desktop.focused = Some(wid(1));

    // Act
    let (tiler, effects) = resume_effects(&mut h, 1, Settings::with_gap(8), &session);

    // Assert -- window 1, about to be hidden, kept the keys.
    assert_eq!(tiler.focused_window(), None);
    let parked = |e: &crate::tiler::Effect| matches!(e, crate::tiler::Effect::FocusDesktop { .. });
    assert!(effects.iter().any(parked), "{effects:?}");
}

#[test]
fn a_monocle_window_that_came_back_without_focus_is_put_in_front() {
    // Arrange -- the second monitor's workspace 1 is in monocle with
    // window 3, with windows 2 and 4 behind it.
    let mut h = Harness::new(2, &[(1, 0), (2, 1), (3, 1), (4, 1)]);
    h.event(WindowEvent::Focused { window: wid(3) });
    h.action(Action::ToggleMonocle);
    let session = record(&h, None);

    // Act -- focus goes to the first monitor.
    let (_, effects) = resume_effects(&mut h, 2, Settings::with_gap(8), &session);

    // Assert -- the windows shown again at the stop used to be left in
    // front of it.
    for behind in [2, 4] {
        let put = crate::tiler::Effect::PutBehind {
            window: wid(behind),
            other: wid(3),
        };
        assert!(effects.contains(&put), "window {behind} is not put behind");
    }
}

#[test]
fn in_global_mode_every_monitor_shows_the_same_workspace() {
    // Arrange -- recorded in per-monitor mode, the second monitor shows
    // workspace 5, the first workspace 1.
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.action(Action::SendToWorkspace(5));
    let session = record(&h, None);
    let mut settings = Settings::with_gap(8);
    settings.workspaces.mode = crate::config::WorkspaceMode::Global;

    // Act
    let (tiler, _) = resume_effects(&mut h, 2, settings, &session);

    // Assert -- the first monitor's workspace goes for both.
    let monitors = tiler.monitors();
    assert_eq!(monitors[0].active_workspace(), 0);
    assert_eq!(monitors[1].active_workspace(), 0);
}
