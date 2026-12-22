//! The life of the media watch thread, with a fake in place of the
//! system (#314).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

use mosaico_core::bar::{MediaCommand, MediaControl, MediaSessionId};
use windows::Win32::Foundation::E_FAIL;

use super::{Found, MediaWatch, Signal};

/// A watch whose first run fails and whose later runs wait for a stop,
/// the starts it made, and what tells that a run failed. Each start is
/// reported on the first channel, and each failure on the second.
fn failing_first() -> (MediaWatch, Receiver<()>, Receiver<()>) {
    let (started, starts) = mpsc::channel::<()>();
    let (failed, failures) = mpsc::channel::<()>();
    let started = Mutex::new(started);
    let runs = AtomicUsize::new(0);
    let watch = MediaWatch::with(
        move || {
            let _ = failed.send(());
        },
        move |_found, _changed, _tx, rx| {
            let _ = started.lock().unwrap().send(());
            if runs.fetch_add(1, Ordering::SeqCst) == 0 {
                return Err(windows::core::Error::from(E_FAIL));
            }
            wait_for_stop(rx);
            Ok(())
        },
    );
    (watch, starts, failures)
}

/// Blocks until `rx` says stop, or nothing can say anything any more.
fn wait_for_stop(rx: &Receiver<Signal>) {
    while let Ok(signal) = rx.recv() {
        if signal == Signal::Stop {
            return;
        }
    }
}

/// A watch whose runs report each start on the channel returned and then
/// wait for a stop.
fn waiting() -> (MediaWatch, Receiver<()>) {
    let (started, starts) = mpsc::channel::<()>();
    let started = Mutex::new(started);
    let watch = MediaWatch::with(
        || {},
        move |_found, _changed, _tx, rx| {
            let _ = started.lock().unwrap().send(());
            wait_for_stop(rx);
            Ok(())
        },
    );
    (watch, starts)
}

fn session() -> MediaSessionId {
    MediaSessionId::new(1)
}

#[test]
fn a_watch_whose_run_fails_reports_media_as_unsupported() {
    // Arrange
    let (watch, _starts, failures) = failing_first();

    // Act
    failures.recv().unwrap();

    // Assert
    assert!(watch.sessions().is_err());
    assert!(watch.send(session(), MediaCommand::Next).is_err());
}

#[test]
fn a_failed_watch_starts_again_when_asked() {
    // Arrange
    let (watch, starts, failures) = failing_first();
    starts.recv().unwrap();
    failures.recv().unwrap();

    // Act
    let restarted = watch.restart_if_dead();

    // Assert
    assert!(restarted);
    starts.recv().unwrap();
    assert!(watch.sessions().is_ok_and(|s| s.is_empty()));
    assert!(watch.send(session(), MediaCommand::Next).is_ok());
}

#[test]
fn asking_a_failed_watch_to_recover_starts_it_again() {
    // Arrange
    let (watch, starts, failures) = failing_first();
    starts.recv().unwrap();
    failures.recv().unwrap();

    // Act
    watch.recover();

    // Assert
    assert!(watch.sessions().is_ok());
    starts.recv().unwrap();
}

#[test]
fn a_watch_that_is_alive_is_not_started_again() {
    // Arrange
    let (watch, starts) = waiting();
    starts.recv().unwrap();

    // Act
    let restarted = watch.restart_if_dead();

    // Assert
    assert!(!restarted);
    assert!(starts.try_recv().is_err());
    assert!(watch.sessions().is_ok());
}

#[test]
fn a_watch_whose_thread_ended_without_giving_up_counts_as_dead() {
    // Arrange
    let watch = MediaWatch::with(|| {}, |_found, _changed, _tx, _rx| Ok(()));
    watch.join();

    // Act
    let sessions = watch.sessions();
    let sent = watch.send(session(), MediaCommand::Next);
    let restarted = watch.restart_if_dead();

    // Assert
    assert!(matches!(&*watch.found.lock().unwrap(), Found::Sessions(_)));
    assert!(sessions.is_err());
    assert!(sent.is_err());
    assert!(restarted);
}

#[test]
fn dropping_a_watch_stops_its_thread() {
    // Arrange
    let (ended, ends): (Sender<()>, Receiver<()>) = mpsc::channel();
    let ended = Arc::new(Mutex::new(ended));
    let (started, starts) = mpsc::channel::<()>();
    let started = Mutex::new(started);
    let watch = MediaWatch::with(
        || {},
        move |_found, _changed, _tx, rx| {
            let _ = started.lock().unwrap().send(());
            wait_for_stop(rx);
            let _ = ended.lock().unwrap().send(());
            Ok(())
        },
    );
    starts.recv().unwrap();

    // Act
    drop(watch);

    // Assert
    assert!(ends.recv().is_ok());
}
