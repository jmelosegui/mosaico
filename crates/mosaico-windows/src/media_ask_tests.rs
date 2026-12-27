//! What happens when a request for a session's text cannot be started
//! (#317).

use std::sync::mpsc::{self, TryRecvError};
use std::sync::{Arc, Mutex};

use mosaico_core::bar::{
    MediaChange, MediaControls, MediaListing, MediaPlayback, MediaRead, MediaSessionId, MediaTicket,
};

use super::fail;
use crate::media::Signal;

/// A read of the one session 1, listed twice, so that it changed while its
/// request was outstanding. Returns the read and the first request.
fn changed_while_asked() -> (Arc<Mutex<MediaRead>>, MediaTicket) {
    let listing = || MediaListing {
        id: MediaSessionId::new(1),
        app: "music".into(),
        playback: MediaPlayback::Playing,
        controls: MediaControls::ALL,
    };
    let mut read = MediaRead::default();
    let first = read.list(vec![listing()], None, MediaChange::Sessions);
    read.list(vec![listing()], None, MediaChange::Session);
    (Arc::new(Mutex::new(read)), first[0])
}

#[test]
fn a_request_that_cannot_start_wakes_the_watch_when_it_made_one_due() {
    // Arrange
    let (reads, ticket) = changed_while_asked();
    let (tx, rx) = mpsc::channel();

    // Act
    fail(&reads, ticket, &tx);

    // Assert
    assert_eq!(rx.try_recv(), Ok(Signal::Answered));
    let due = reads.lock().unwrap().due();
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].asked(), ticket.asked());
}

#[test]
fn a_retry_that_cannot_start_either_wakes_the_watch_once_and_ends_there() {
    // Arrange
    let (reads, ticket) = changed_while_asked();
    let (tx, rx) = mpsc::channel();
    fail(&reads, ticket, &tx);
    let retry = reads.lock().unwrap().due()[0];
    while rx.try_recv().is_ok() {}

    // Act
    fail(&reads, retry, &tx);

    // Assert
    assert_eq!(rx.try_recv(), Ok(Signal::Answered));
    assert!(reads.lock().unwrap().due().is_empty());
    assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
}
