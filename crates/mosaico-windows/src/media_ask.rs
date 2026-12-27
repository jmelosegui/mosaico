//! Asking the system for what a session plays without waiting for it.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};

use mosaico_core::bar::{MediaAsked, MediaRead, MediaTicket};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
};
use windows::core::Ref;
use windows_future::{AsyncOperationCompletedHandler, IAsyncOperation};

use super::Signal;
use super::media_sessions::Listed;

/// The read the thread is putting together, which answers are added to
/// from the thread the system answers on.
pub(super) type Reads = Arc<Mutex<MediaRead>>;

/// Starts the requests `tickets` stand for, each from the session it is
/// about: a listed one by its id, the current one as the manager has it
/// now. A request that cannot be started is answered as if the application
/// had no text to give.
pub(super) fn ask_all(
    tickets: Vec<MediaTicket>,
    manager: &Manager,
    listed: &Listed,
    reads: &Reads,
    tx: &Sender<Signal>,
) {
    for ticket in tickets {
        let session = match ticket.asked() {
            MediaAsked::Session(id) => (listed.iter())
                .find(|(listed, _)| *listed == id)
                .map(|(_, session)| session.clone()),
            MediaAsked::Current => manager.GetCurrentSession().ok(),
        };
        match session {
            Some(session) => ask(&session, ticket, reads, tx),
            None => fail(reads, ticket, tx),
        }
    }
}

/// Starts asking `session` for its title and artist, for `ticket`.
/// Nothing waits for the answer: when it comes, the system's thread adds
/// it to `reads` and tells `tx`. An application that never answers
/// costs the thread nothing, and its session no more than its text.
fn ask(session: &Session, ticket: MediaTicket, reads: &Reads, tx: &Sender<Signal>) {
    let (answers, wake) = (Arc::clone(reads), tx.clone());
    let handler = AsyncOperationCompletedHandler::new(
        move |done: Ref<'_, IAsyncOperation<Properties>>, _status| {
            let text = done.ok().and_then(|operation| operation.GetResults()).ok();
            if give(&answers, ticket, text.as_ref().and_then(text_of)) {
                let _ = wake.send(Signal::Answered);
            }
            Ok(())
        },
    );
    let started = session
        .TryGetMediaPropertiesAsync()
        .and_then(|operation| operation.SetCompleted(&handler));
    if let Err(e) = started {
        mosaico_core::log_debug!("the media session would not say what it plays: {e}");
        fail(reads, ticket, tx);
    }
}

/// Adds an answer to `reads`, and says whether it counted.
fn give(reads: &Reads, ticket: MediaTicket, text: Option<(String, String)>) -> bool {
    let mut reads = reads.lock().unwrap_or_else(PoisonError::into_inner);
    reads.answer(ticket, text)
}

/// The title and artist of `properties`.
fn text_of(properties: &Properties) -> Option<(String, String)> {
    Some((
        properties.Title().ok()?.to_string_lossy(),
        properties.Artist().ok()?.to_string_lossy(),
    ))
}

/// Answers `ticket` as if the application had no text to give, because
/// its request could not be started. That can make a retry due, so the
/// watch is woken to start it, as the handler does for an answer. A retry
/// that fails again makes nothing due, so this cannot go round forever.
pub(super) fn fail(reads: &Reads, ticket: MediaTicket, tx: &Sender<Signal>) {
    if give(reads, ticket, None) {
        let _ = tx.send(Signal::Answered);
    }
}

#[cfg(test)]
#[path = "media_ask_tests.rs"]
mod tests;
