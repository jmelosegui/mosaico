//! A read of the media sessions, put together from answers that arrive
//! in any order, with at most one request outstanding for each session.
//!
//! What a session plays is only known once its application answers, and
//! an application may never answer. So the platform lists the sessions
//! with what it could tell at once, and each answer fills in one session.
//! A session that has not answered is left out, and costs nothing else:
//! the others show as soon as they answer.
//!
//! Each session has at most one request outstanding. Listing the sessions
//! again does not ask a session whose request has not come back: it is
//! marked as changed meanwhile, and asked again when it answers. So a
//! player that reports changes faster than another answers never starves
//! it, and an application that never answers is asked once, not once for
//! each change. The current session is asked the same way, except that
//! what it answers after the current session changed describes the one
//! before, and is discarded.
//!
//! When sessions come or go the platform numbers them anew, and what was
//! asked before may name another session now, so those answers are dropped
//! and every session is asked afresh.

use super::media_current::{Current, Listing, current_of};
use super::media_request::Request;
use super::media_request::{MediaAsked, MediaChange, MediaTicket};
use super::{MediaControls, MediaPlayback, MediaSession, MediaSessionId};

/// A session the platform lists, with what it could tell without waiting
/// for the application: everything but the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaListing {
    /// Which session it is.
    pub id: MediaSessionId,
    /// Which application it is, as the platform names it.
    pub app: String,
    /// What it is doing with its media.
    pub playback: MediaPlayback,
    /// The commands it takes.
    pub controls: MediaControls,
}

/// A title and an artist.
type Text = (String, String);

/// What is known of the text of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Known {
    /// Not answered yet.
    Pending,
    /// The application answered that it has none to give.
    Unreadable,
    /// Its title and artist.
    Text(Text),
}

/// A listed session and what is known of its text.
#[derive(Debug)]
struct Slot {
    listing: MediaListing,
    text: Known,
    request: Request,
}

/// The sessions as the platform last listed them, with what they answered.
#[derive(Debug)]
pub struct MediaRead {
    /// How many times the sessions were numbered anew.
    generation: u64,
    /// The listed sessions, in the order they were listed.
    slots: Vec<Slot>,
    /// The application of the current session, when there is one.
    current_app: Option<String>,
    /// The text of the current session, when it has answered.
    current_text: Option<Text>,
    /// Where the request for the text of the current session is.
    current_request: Request,
    /// Whether the current session changed while its request was
    /// outstanding, so the answer describes the one before.
    current_discard: bool,
    /// The requests to start, after an answer.
    due: Vec<MediaTicket>,
}

impl Default for MediaRead {
    fn default() -> Self {
        Self {
            generation: 0,
            slots: Vec::new(),
            current_app: None,
            current_text: None,
            current_request: Request::Idle,
            current_discard: false,
            due: Vec::new(),
        }
    }
}

impl MediaRead {
    /// Lists `listed`, whose current session belongs to the application
    /// `current` if there is one, and returns the requests to start. A
    /// session whose request is outstanding gets none: it is asked again
    /// once it answers (see [`due`](Self::due)).
    ///
    /// A session that was answered before keeps its text until its new
    /// answer arrives, so listing again does not blank the list. The same
    /// goes for the text of the current session of the same application.
    pub fn list(
        &mut self,
        listed: Vec<MediaListing>,
        current: Option<String>,
        change: MediaChange,
    ) -> Vec<MediaTicket> {
        let renumbered = change == MediaChange::Sessions;
        if renumbered {
            self.generation += 1;
            self.due.clear();
            self.current_request = Request::Idle;
            self.current_discard = false;
        }
        let before = std::mem::take(&mut self.slots);
        let mut tickets = Vec::new();
        for listing in listed {
            let kept = before.iter().find(|slot| slot.listing.id == listing.id);
            let (text, mut request) = match kept {
                Some(slot) if !renumbered => (slot.text.clone(), slot.request),
                _ => (Known::Pending, Request::Idle),
            };
            let text = if matches!(text, Known::Text(_)) {
                text
            } else {
                Known::Pending
            };
            if request.changed() {
                tickets.push(self.ticket(MediaAsked::Session(listing.id)));
            }
            self.slots.push(Slot {
                listing,
                text,
                request,
            });
        }
        let moved = change != MediaChange::Session || self.current_app != current;
        if self.current_app != current {
            self.current_text = None;
        }
        self.current_app = current;
        if moved && self.current_request != Request::Idle {
            self.current_discard = true;
        }
        let starts = self.current_request.changed();
        if starts && self.current_app.is_none() {
            self.current_request = Request::Idle;
        } else if starts {
            tickets.push(self.ticket(MediaAsked::Current));
        }
        tickets.splice(0..0, std::mem::take(&mut self.due));
        tickets
    }

    /// The requests to start now that answers arrived: those for what
    /// changed while it was asked, and for the current session whose
    /// answer was discarded.
    pub fn due(&mut self) -> Vec<MediaTicket> {
        std::mem::take(&mut self.due)
    }

    /// Takes the answer to a request, `None` when the application could
    /// not give its text, and says whether it counts. It does not when the
    /// sessions were numbered anew since the request started, or the
    /// session left. A counted answer may make a request due.
    pub fn answer(&mut self, ticket: MediaTicket, text: Option<Text>) -> bool {
        if ticket.generation != self.generation {
            return false;
        }
        match ticket.asked {
            MediaAsked::Session(id) => {
                let Some(slot) = self.slots.iter_mut().find(|slot| slot.listing.id == id) else {
                    return false;
                };
                match slot.request {
                    Request::Idle => return false,
                    Request::Asked => slot.request = Request::Idle,
                    Request::AskedAgain => {
                        slot.request = Request::Asked;
                        self.due.push(ticket);
                    }
                }
                slot.text = text.map_or(Known::Unreadable, Known::Text);
                true
            }
            MediaAsked::Current => {
                match self.current_request {
                    Request::Idle => return false,
                    Request::Asked => self.current_text = text,
                    Request::AskedAgain => {
                        // It describes the current session before when that
                        // changed meanwhile, and is about this one otherwise.
                        if !std::mem::take(&mut self.current_discard) {
                            self.current_text = text;
                        }
                        self.current_request = Request::Idle;
                        if self.current_app.is_some() {
                            self.current_request = Request::Asked;
                            self.due.push(ticket);
                        }
                        return true;
                    }
                }
                self.current_request = Request::Idle;
                true
            }
        }
    }

    /// The ticket of a request about `asked` that starts now.
    fn ticket(&self, asked: MediaAsked) -> MediaTicket {
        MediaTicket {
            generation: self.generation,
            asked,
        }
    }

    /// The sessions that have answered, in the order they were listed. At
    /// most one is marked current.
    pub fn sessions(&self) -> Vec<MediaSession> {
        let mut shown: Vec<MediaSession> = Vec::new();
        let mut texts: Vec<Listing> = Vec::new();
        for slot in &self.slots {
            let Known::Text((title, artist)) = &slot.text else {
                continue;
            };
            texts.push(Listing {
                app: slot.listing.app.clone(),
                text: (title.clone(), artist.clone()),
            });
            shown.push(MediaSession {
                id: slot.listing.id,
                artist: artist.clone(),
                title: title.clone(),
                playback: slot.listing.playback,
                current: false,
                controls: slot.listing.controls,
            });
        }
        let current = self.current_app.as_ref().map(|app| Current {
            app: app.clone(),
            text: self.current_text.clone(),
        });
        if let Some(index) = current_of(&texts, current.as_ref()) {
            shown[index].current = true;
        }
        shown
    }
}

#[cfg(test)]
#[path = "tests/media_read_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/media_requests_tests.rs"]
mod requests_tests;

#[cfg(test)]
#[path = "tests/media_current_request_tests.rs"]
mod current_request_tests;
