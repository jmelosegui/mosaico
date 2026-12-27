//! A read of the media sessions, put together from answers that arrive
//! in any order.
//!
//! What a session plays is only known once its application answers, and
//! an application may never answer. So a read starts from what the
//! platform could tell at once, and each answer fills in one session. A
//! session that has not answered is left out, and costs nothing else:
//! the others show as soon as they answer. An answer to a read that a
//! later one replaced says nothing about the sessions now, and is dropped.

use super::media_current::{Current, Listing, current_of};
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

/// What made the platform list the sessions again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaChange {
    /// Sessions came or went, so every session is numbered anew.
    Sessions,
    /// The current session, or what a session plays, changed.
    Session,
}

/// A request that was started, which its answer is given back with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaTicket {
    generation: u64,
    asked: MediaAsked,
}

impl MediaTicket {
    /// What the request is about.
    pub fn asked(self) -> MediaAsked {
        self.asked
    }
}

/// What a request was about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAsked {
    /// The title and artist of a session.
    Session(MediaSessionId),
    /// The title and artist of the session the platform takes as current.
    Current,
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
}

/// The sessions as the latest read found them so far.
#[derive(Debug, Default)]
pub struct MediaRead {
    /// The number of the latest read.
    latest: u64,
    /// The sessions the latest read listed, in the order it listed them.
    slots: Vec<Slot>,
    /// The application of the current session, when there is one.
    current_app: Option<String>,
    /// The text of the current session, when it has answered.
    current_text: Option<Text>,
}

impl MediaRead {
    /// Lists `listed`, whose current session belongs to the application
    /// `current` if there is one, and returns the requests to start.
    ///
    /// A session that was answered before keeps its text until its new
    /// answer arrives, so listing again does not blank the list.
    pub fn list(
        &mut self,
        listed: Vec<MediaListing>,
        current: Option<String>,
        _change: MediaChange,
    ) -> Vec<MediaTicket> {
        self.latest += 1;
        let before = std::mem::take(&mut self.slots);
        self.slots = listed
            .into_iter()
            .map(|listing| {
                let kept = before.iter().find(|slot| slot.listing.id == listing.id);
                let text = match kept.map(|slot| &slot.text) {
                    Some(Known::Text(text)) => Known::Text(text.clone()),
                    _ => Known::Pending,
                };
                Slot { listing, text }
            })
            .collect();
        if self.current_app != current {
            self.current_text = None;
        }
        self.current_app = current;
        let ticket = |asked| MediaTicket {
            generation: self.latest,
            asked,
        };
        let mut tickets: Vec<MediaTicket> = (self.slots.iter())
            .map(|slot| ticket(MediaAsked::Session(slot.listing.id)))
            .collect();
        if self.current_app.is_some() {
            tickets.push(ticket(MediaAsked::Current));
        }
        tickets
    }

    /// The requests to start now that answers arrived.
    pub fn due(&mut self) -> Vec<MediaTicket> {
        Vec::new()
    }

    /// Takes the answer to a request, `None` when the application could
    /// not give its text, and says whether it counts.
    pub fn answer(&mut self, ticket: MediaTicket, text: Option<Text>) -> bool {
        if ticket.generation != self.latest {
            return false;
        }
        match ticket.asked {
            MediaAsked::Session(id) => {
                let Some(slot) = self.slots.iter_mut().find(|slot| slot.listing.id == id) else {
                    return false;
                };
                slot.text = text.map_or(Known::Unreadable, Known::Text);
                true
            }
            MediaAsked::Current => {
                if self.current_app.is_none() {
                    return false;
                }
                self.current_text = text;
                true
            }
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
