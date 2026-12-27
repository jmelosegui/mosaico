//! Asking the system for what a session plays without waiting for it.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};

use mosaico_core::bar::{MediaAsked, MediaRead, MediaReadId};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
};
use windows::core::Ref;
use windows_future::{AsyncOperationCompletedHandler, IAsyncOperation};

use super::Signal;

/// The read the thread is putting together, which answers are added to
/// from the thread the system answers on.
pub(super) type Reads = Arc<Mutex<MediaRead>>;

/// Starts asking `session` for its title and artist, for the read `read`.
/// Nothing waits for the answer: when it comes, the system's thread adds
/// it to `reads` and tells `tx`. An application that never answers
/// costs the thread nothing, and its session no more than its text.
pub(super) fn ask(
    session: &Session,
    read: MediaReadId,
    asked: MediaAsked,
    reads: &Reads,
    tx: &Sender<Signal>,
) {
    let (answers, wake) = (Arc::clone(reads), tx.clone());
    let handler = AsyncOperationCompletedHandler::new(
        move |done: Ref<'_, IAsyncOperation<Properties>>, _status| {
            let text = done.ok().and_then(|operation| operation.GetResults()).ok();
            let counted = give(&answers, read, asked, text.as_ref().and_then(text_of));
            if counted {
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
        give(reads, read, asked, None);
    }
}

/// Adds an answer to `reads`, and says whether it counted.
fn give(
    reads: &Reads,
    read: MediaReadId,
    asked: MediaAsked,
    text: Option<(String, String)>,
) -> bool {
    let mut reads = reads.lock().unwrap_or_else(PoisonError::into_inner);
    reads.answer(read, asked, text)
}

/// The title and artist of `properties`.
fn text_of(properties: &Properties) -> Option<(String, String)> {
    Some((
        properties.Title().ok()?.to_string_lossy(),
        properties.Artist().ok()?.to_string_lossy(),
    ))
}
