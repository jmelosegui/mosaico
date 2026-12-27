//! The loop of the media watch thread, which only ever waits for what
//! its channel brings.

use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};

use mosaico_core::bar::{MediaChange, MediaRead};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
use windows::core::Ref;
use windows_future::{AsyncOperationCompletedHandler, IAsyncOperation};

use super::ask::ask_all;
use super::ids::Ids;
use super::media_sessions::{Listed, Watched, send, signal, start};
use super::{Found, Signal, next, store};

/// Where the system leaves the manager, or why it could not.
type Arrival = Arc<Mutex<Option<windows::core::Result<Manager>>>>;

/// The manager of the sessions, and what is watching it.
struct Active {
    manager: Manager,
    sessions_token: i64,
    current_token: i64,
    watched: Watched,
    /// The sessions as last read, for commands to find theirs among.
    listed: Listed,
}

impl Active {
    /// Watches the changes of `manager`, which wake the thread through `tx`.
    fn new(manager: Manager, tx: &Sender<Signal>) -> windows::core::Result<Self> {
        let sessions_token =
            manager.SessionsChanged(&TypedEventHandler::new(signal(tx, Signal::Sessions)))?;
        let current_token =
            manager.CurrentSessionChanged(&TypedEventHandler::new(signal(tx, Signal::Current)))?;
        Ok(Self {
            manager,
            sessions_token,
            current_token,
            watched: Watched::default(),
            listed: Listed::new(),
        })
    }

    /// Stops watching.
    fn stop(mut self) {
        self.watched.stop();
        let _ = self.manager.RemoveSessionsChanged(self.sessions_token);
        let _ = self.manager.RemoveCurrentSessionChanged(self.current_token);
    }
}

/// Watches the sessions into `found` until the watch is dropped, calling
/// `changed` each time they change, and passes on the commands that arrive
/// in `rx`. Fails when the system does not give its sessions or the changes
/// to them.
///
/// Nothing here waits for the system: the manager and what each session
/// plays are asked for, and the answers come through `rx` like the
/// changes do (see [`Signal::Answered`]). So commands are passed on
/// whatever has not answered, and the watch ends when it is dropped.
pub(super) fn watch(
    found: &Mutex<Found>,
    changed: &(dyn Fn() + Send + Sync),
    tx: &Sender<Signal>,
    rx: &Receiver<Signal>,
) -> windows::core::Result<()> {
    let arrival: Arrival = Arc::default();
    request_manager(&arrival, tx)?;
    let reads = Arc::new(Mutex::new(MediaRead::default()));
    let mut ids = Ids::default();
    let mut active: Option<Active> = None;
    let mut signal = Signal::Sessions;
    loop {
        if active.is_none() {
            let arrived = arrival
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            active = arrived
                .transpose()?
                .map(|m| Active::new(m, tx))
                .transpose()?;
        }
        if let Some(active) = &mut active {
            if signal == Signal::Sessions {
                // Which session is which cannot be told any more.
                ids.forget();
                active.watched.replace(&active.manager, tx);
            }
            if signal == Signal::Answered {
                let due = reads.lock().unwrap_or_else(PoisonError::into_inner).due();
                ask_all(due, &active.manager, &active.listed, &reads, tx);
            } else {
                let change = match signal {
                    Signal::Sessions => MediaChange::Sessions,
                    Signal::Current => MediaChange::Current,
                    _ => MediaChange::Session,
                };
                active.listed = start(&active.manager, &mut ids, change, &reads, tx);
            }
        }
        let now = reads
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .sessions();
        let count = now.len();
        if store(found, now) {
            mosaico_core::log_debug!("the media applications changed, {count} report media");
            changed();
        }
        let listed = active.as_ref().map(|active| &active.listed);
        match next(rx, |id, command| {
            if let Some(listed) = listed {
                send(listed, id, command);
            }
        }) {
            Some(woken) => signal = woken,
            None => break,
        }
    }
    if let Some(active) = active {
        active.stop();
    }
    Ok(())
}

/// Asks the system for the manager of the sessions without waiting. It
/// is left in `arrival`, and `tx` is told to read the sessions.
fn request_manager(arrival: &Arrival, tx: &Sender<Signal>) -> windows::core::Result<()> {
    let (arrival, wake) = (Arc::clone(arrival), tx.clone());
    let handler = AsyncOperationCompletedHandler::new(
        move |done: Ref<'_, IAsyncOperation<Manager>>, _status| {
            let manager = done.ok().and_then(|operation| operation.GetResults());
            *arrival.lock().unwrap_or_else(PoisonError::into_inner) = Some(manager);
            let _ = wake.send(Signal::Sessions);
            Ok(())
        },
    );
    Manager::RequestAsync()?.SetCompleted(&handler)
}
