// ABOUTME: Reads each device's newest snapshot into the Briefing roster it shows.
// ABOUTME: Pins one reader to one host and connection and replaces the roster whole.
//! The desktop's ingestion of Briefing's roster: an endpoint's newest snapshot
//! read into the rows a person chooses a session from.
//!
//! The reader is the client's ([`spaceport_client::briefing_roster`]); this
//! module decides only when to call it and what its refusals mean here. The
//! host is the endpoint's [`ConnectTarget`], because that names the daemon the
//! rows were read from rather than the machine: two sessions on one machine are
//! two rosters. The connection generation is the endpoint's own counter, so a
//! reading from a connection this endpoint no longer holds is never joined to
//! the roster of the one it does.
//!
//! A switch starts a new reader. Another target, another counted connection
//! start or another daemon boot is another roster, so its first reading
//! replaces the roster whole and no row of the old host, boot or revision
//! survives the switch. Within one attachment a newer revision replaces the
//! roster whole, the same revision changes nothing, and an older revision
//! cannot undo the roster in hand.
//!
//! The newest snapshot is read, not only the committed one: a roster says what
//! the daemon last reported, which is metadata, and carries no terminal cells.
//! Nothing here reads a clock — the caller passes the time it took the
//! snapshot — and nothing renders, focuses, attaches to or asks a terminal. The
//! roster is prepared state; drawing reads it and never asks a daemon.
//!
//! What a person had in a visit they left for its terminal is kept beside the
//! roster, in [`return_path`], until they come back. The rows a window draws are
//! [`list`]'s: each is keyed by the session it names, carries the age of the
//! reading behind it, and the list says what the person's selection is not when
//! the reading no longer names it. [`roster_list`] draws those rows and hands the
//! exact session of the row a person acts on to the window that owns the action.
//! The detail a person opens is [`visit`]'s: [`detail`] draws the prepared
//! catch-up it hands back, and drawing that reads no record and marks nothing.
//! [`roster_detail`] draws the two as one surface and hands the exact row a
//! person acted on back to the window, named with the endpoint instance and the
//! attachment the frame drew it on.

use spaceport_client::{
    ConnectTarget,
    briefing_roster::{Attachment, Refusal, RosterReader},
    protocol::ClientShellSnapshot,
    session_key::ConnectionGeneration,
};
use std::convert::Infallible;

// #764's desktop slice hands this to the window when the person leaves for a
// terminal; until it lands only the module's own tests construct it.
// Dated 2026-12-16.
#[allow(dead_code)]
pub(crate) mod return_path;

pub(crate) mod history;

/// What a Herdr 1 snapshot never names: a herdr-core terminal, a provider
/// conversation and a structured request. Keeping the three uninhabited says
/// so, so no row can claim one.
type Unnamed = Infallible;

/// The reader one attachment's rosters are read with.
type Reader = RosterReader<ConnectTarget, Unnamed, Unnamed, Unnamed>;

/// The whole roster one reading published: the rows a person selects from.
pub(crate) type Held =
    spaceport_client::briefing_roster::Roster<ConnectTarget, Unnamed, Unnamed, Unnamed>;

/// The Briefing roster a window shows for one endpoint.
pub(crate) struct Roster {
    /// The host and connection generation every row of the roster in hand was
    /// read in.
    attachment: Attachment<ConnectTarget>,
    /// The reader for `attachment`. Another attachment gets a new reader,
    /// because one reader never adopts another connection's reading.
    reader: Reader,
}

impl Roster {
    /// A roster pinned to `target`'s connection `generation`, holding nothing
    /// until it reads.
    pub(crate) fn new(target: ConnectTarget, generation: u64) -> Self {
        let attachment = Attachment::new(target, ConnectionGeneration::new(generation));
        Self {
            reader: Reader::new(attachment.clone()),
            attachment,
        }
    }

    /// Reads `snapshot`, the newest metadata `target`'s connection `generation`
    /// held at `observed_at_ms`, and answers nothing: the roster in hand is
    /// what a caller draws.
    ///
    /// `snapshot` is `None` before the connection has one. The attachment is
    /// checked first, so a retargeted endpoint or a counted connection start
    /// drops the old roster even before its new snapshot arrives.
    pub(crate) fn read(
        &mut self,
        target: &ConnectTarget,
        generation: u64,
        snapshot: Option<&ClientShellSnapshot>,
        observed_at_ms: u64,
    ) {
        let attachment = Attachment::new(target.clone(), ConnectionGeneration::new(generation));
        if self.attachment != attachment {
            self.reader = Reader::new(attachment.clone());
            self.attachment = attachment;
        }
        let Some(snapshot) = snapshot else {
            return;
        };
        match self.reader.read(&self.attachment, snapshot, observed_at_ms) {
            Ok(_) => {}
            // An older snapshot from the same boot cannot undo a newer roster.
            Err(Refusal::Revision) => {}
            // Another host, connection or daemon boot is another roster: its
            // first reading replaces this one whole rather than joining it.
            Err(Refusal::Host | Refusal::Connection | Refusal::Boot) => {
                self.reader = Reader::new(self.attachment.clone());
                let _ = self.reader.read(&self.attachment, snapshot, observed_at_ms);
            }
        }
    }

    /// The roster the last reading published, or `None` before the first
    /// reading. A window draws it and resolves its selection against it; nothing
    /// here reads a daemon for it.
    pub(crate) fn held(&self) -> Option<&Held> {
        self.reader.roster()
    }

    /// The host and counted connection start this roster is pinned to,
    /// whether or not a reading has arrived. A frame draws its rows on it and a
    /// row action names it, so a delayed action is told from one the reading in
    /// hand can still serve.
    #[allow(
        dead_code,
        reason = "2026-12-16: no window draws the combined roster and detail yet (#752, #758)"
    )]
    pub(crate) fn attachment(&self) -> &Attachment<ConnectTarget> {
        &self.attachment
    }
}

pub(crate) mod detail;
pub(crate) mod list;
pub(crate) mod mark;
pub(crate) mod open;
pub(crate) mod roster_detail;
pub(crate) mod roster_list;
pub(crate) mod selection;
pub(crate) mod surface;
pub(crate) use surface::BriefingSurface;
pub(crate) mod status;
#[cfg(test)]
pub(crate) use status::Refusal as StatusRefusal;
pub(crate) mod visit;

#[cfg(test)]
pub(crate) mod tests;
