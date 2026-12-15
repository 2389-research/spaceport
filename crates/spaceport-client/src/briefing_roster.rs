// ABOUTME: Reads one Herdr 1 snapshot into the whole Briefing roster a window shows.
// ABOUTME: Refuses a reading from another host, connection or boot instead of joining rows.
//! The desktop half of Briefing's roster: one reading of the daemon's
//! authoritative snapshot, turned into the rows a person selects from.
//!
//! A row answers "which session is this, and what did the daemon last say about
//! it?" and nothing else. [`Observation`] already carries the session's
//! identity, its provenance, the reading, the interval's coverage and any
//! structured request, so this module decides only which sessions a snapshot
//! names and which readings may join the roster a window is showing.
//!
//! **One reader is one connection.** A [`RosterReader`] is attached to one
//! [`Attachment`]: a host and the connection generation counted on it. It
//! answers readings that name that attachment and refuses the rest. A reading
//! from another host is refused rather than shown, because a pane id exists on
//! every host: after a host switch, a snapshot still in flight from the host the
//! person left must land nowhere instead of replacing the roster under the new
//! one. The switch itself is a new reader, whose first reading replaces the
//! roster whole. Nothing here edits a list row by row or carries a row of a
//! previous host, boot or revision into a new one.
//!
//! A reading from another connection generation is refused for the same reason,
//! and it is why the counter is kept beside the identity rather than inside it
//! ([`crate::session_key`]). A reading from another daemon boot is refused too:
//! a pane id belongs to one boot, so rows read from one boot never join a roster
//! of another, and a snapshot that names no boot is refused because nothing in
//! it can be attributed to a daemon. Within one boot, a snapshot older than the
//! roster in hand is refused, so a staged snapshot cannot undo a newer roster;
//! the same revision read again changes nothing, so a duplicate delivery is
//! harmless.
//!
//! **What a snapshot may say about a session.** The protocol gives each listed
//! agent a pane, a status and the agent's own state-change sequence, so a row's
//! place is a Herdr 1 pane ([`Place::Herdr`](crate::session_key::Place::Herdr))
//! in the snapshot's boot, its reading is that status verbatim, and its
//! [`Source`] is the boot, the snapshot revision and that sequence. A snapshot
//! never identifies the provider's own conversation, so a row records none: a
//! caller that verified one records it on its own key and revalidates before it
//! navigates or delivers anything. Names, titles and display agents are display
//! only and never enter a row's identity, so a rename cannot turn a row into a
//! different session: whatever a row draws comes from the same snapshot at the
//! revision the roster names. A listed session that names no place gets no row
//! and is counted instead ([`Roster::unidentified`]), so a roster never claims to
//! hold every listed agent when it does not.
//!
//! A pane id listed twice identifies nothing either: the daemon listed two
//! readings for one session, and no rule here may prefer one of them. Neither
//! the first listing nor the later status is chosen; both entries get no row and
//! are counted instead ([`Roster::ambiguous`]), and the listings that do name
//! one session each keep their rows in the daemon's order. A duplicate is a
//! reading this module cannot attribute, not a fault to repair.
//!
//! **A roster is a reading, not a view.** It is built from one snapshot alone,
//! so it holds no selection, focus, scroll position, filter or display order
//! chosen for a window, and this module reads no view to build it. A caller may
//! show some of the rows, but the roster it holds is the whole reading at one
//! revision: two callers that show different parts of it still hold the same
//! value, and nothing a window decides changes what the snapshot said.
//!
//! **A status is not a request and not an action.** A snapshot reports a status;
//! it never carries a question, fields, a choice or a reply route, so every
//! row's request is absent and `Blocked` stays "the agent waits for the person,
//! without saying what for". Nothing here focuses, resizes, attaches to or reads
//! a terminal, sends input, reads a cell, or derives an action from a status. It
//! reads no clock either: the caller supplies the time it observed the snapshot,
//! so a reader and a test decide every time in a row.
//!
//! **Coverage.** A reader that keeps no history retains nothing for the interval
//! since its last check, so every row states [`Coverage::None`] and the caller
//! shows the gap rather than "nothing happened". Whoever keeps the bounded
//! history states its own coverage on the rows it holds.

use crate::{
    briefing_observation::{Coverage, Observation, Reading, Report, Source},
    protocol::{ClientShellAgent, ClientShellSnapshot},
    session_key::{ConnectionGeneration, Location, SessionKey},
};
use std::{cmp::Ordering, collections::HashMap, sync::Arc};

/// One connection a window reads: the host, and how many times that host's
/// connection has started.
///
/// A host and a generation are compared together because neither is an identity
/// on its own: a pane id is unique only inside one daemon boot on one host, and
/// the generation says which start of the connection produced a reading.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct Attachment<H> {
    generation: ConnectionGeneration,
    host: H,
}

impl<H> Attachment<H> {
    pub fn new(host: H, generation: ConnectionGeneration) -> Self {
        Self { generation, host }
    }

    /// The host whose daemon the reading came from.
    pub fn host(&self) -> &H {
        &self.host
    }

    pub fn generation(&self) -> ConnectionGeneration {
        self.generation
    }
}

/// Why one reading cannot join the roster a window is showing.
///
/// A refusal is a decision, not a fault: the caller says what changed and asks
/// for a fresh choice instead of showing a substitute. Its text belongs to the
/// client, which localizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The reading names another host than the one this reader is attached to.
    /// A pane id exists on every host, so this reading may not be shown as
    /// this window's.
    Host,
    /// The reading was taken in another connection generation: this reader is
    /// not attached to the connection that produced it, so nothing read before
    /// that connection started is known here.
    Connection,
    /// The snapshot names another daemon boot than the roster in hand, or no
    /// boot at all. A pane id belongs to one boot.
    Boot,
    /// A snapshot older than the roster in hand, read from the same boot.
    Revision,
}

/// The whole Briefing roster one window shows, read from one snapshot.
///
/// It is one value so that a caller publishes it as one value. Every row here
/// was read together, at one `observed_at_ms`, in one attachment, from one boot
/// at one revision, so replacing the list cannot leave a row of another host,
/// boot or revision in place.
#[derive(Clone, Debug)]
pub struct Roster<H, T, C, R> {
    ambiguous: usize,
    attachment: Attachment<H>,
    boot: String,
    observed_at_ms: u64,
    revision: u64,
    rows: Vec<Observation<SessionKey<H, T, C>, R>>,
    unidentified: usize,
}

impl<H, T, C, R> Roster<H, T, C, R> {
    /// How many listed entries named a pane that another listed entry named
    /// too. Such a pane identifies no one reading, so neither entry gets a row:
    /// the caller states them rather than showing one of two readings as if the
    /// daemon had listed one.
    pub fn ambiguous(&self) -> usize {
        self.ambiguous
    }

    /// The host and connection generation every row was read in.
    pub fn attachment(&self) -> &Attachment<H> {
        &self.attachment
    }

    /// The daemon boot every row was read from.
    pub fn boot(&self) -> &str {
        &self.boot
    }

    /// The snapshot revision every row was read from.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// When the caller read the snapshot these rows came from, by its clock.
    pub fn observed_at_ms(&self) -> u64 {
        self.observed_at_ms
    }

    /// One row per listed agent session, in the order the daemon listed them.
    pub fn rows(&self) -> &[Observation<SessionKey<H, T, C>, R>] {
        &self.rows
    }

    /// How many sessions the snapshot listed that name no place, so no row can
    /// hold them. The caller states them rather than showing a shorter list as
    /// if it were the whole one.
    pub fn unidentified(&self) -> usize {
        self.unidentified
    }
}

/// The replacement roster, or `None` when the current one still applies.
pub type Replacement<H, T, C, R> = Option<Arc<Roster<H, T, C, R>>>;

/// Reads the snapshots one window takes into the roster it shows.
///
/// A reader reads for one [`Attachment`] only. Another host or another
/// connection is another reader, so a switch replaces the roster whole instead
/// of joining two hosts' rows, and a reading that names another host or another
/// generation is refused instead of adopted.
#[derive(Debug)]
pub struct RosterReader<H, T, C, R> {
    attachment: Attachment<H>,
    roster: Option<Arc<Roster<H, T, C, R>>>,
}

impl<H, T, C, R> RosterReader<H, T, C, R>
where
    H: Clone + PartialEq,
{
    /// A reader for `attachment`, holding no roster until it reads.
    pub fn new(attachment: Attachment<H>) -> Self {
        Self {
            attachment,
            roster: None,
        }
    }

    /// The connection this reader reads for.
    pub fn attachment(&self) -> &Attachment<H> {
        &self.attachment
    }

    /// The roster to show now, or `None` before the first reading.
    pub fn roster(&self) -> Option<&Roster<H, T, C, R>> {
        self.roster.as_deref()
    }

    /// Reads `snapshot`, which `from` produced at `observed_at_ms`, and answers
    /// the whole roster to show now.
    ///
    /// `Ok(None)` means the roster in hand already holds this reading, so the
    /// caller publishes nothing. `Err` is a refusal: the reading belongs to
    /// another host, connection or daemon boot, or it is older than the roster
    /// in hand, and that roster is left exactly as it was.
    pub fn read(
        &mut self,
        from: &Attachment<H>,
        snapshot: &ClientShellSnapshot,
        observed_at_ms: u64,
    ) -> Result<Replacement<H, T, C, R>, Refusal> {
        self.admit(from, snapshot)?;
        if let Some(held) = self.roster.as_deref() {
            match snapshot.revision.cmp(&held.revision) {
                Ordering::Less => return Err(Refusal::Revision),
                Ordering::Equal => return Ok(None),
                Ordering::Greater => {}
            }
        }
        let roster = Arc::new(self.read_snapshot(snapshot, observed_at_ms));
        self.roster = Some(Arc::clone(&roster));
        Ok(Some(roster))
    }

    /// Whether `from` and `snapshot` describe the connection and daemon the
    /// roster in hand was read from.
    fn admit(&self, from: &Attachment<H>, snapshot: &ClientShellSnapshot) -> Result<(), Refusal> {
        if from.host != self.attachment.host {
            return Err(Refusal::Host);
        }
        if from.generation != self.attachment.generation {
            return Err(Refusal::Connection);
        }
        if snapshot.boot_id.is_empty() {
            return Err(Refusal::Boot);
        }
        if self
            .roster
            .as_deref()
            .is_some_and(|held| held.boot != snapshot.boot_id)
        {
            return Err(Refusal::Boot);
        }
        Ok(())
    }

    fn read_snapshot(
        &self,
        snapshot: &ClientShellSnapshot,
        observed_at_ms: u64,
    ) -> Roster<H, T, C, R> {
        let listings = pane_listings(snapshot);
        let mut rows = Vec::with_capacity(snapshot.agents.len());
        let mut unidentified = 0;
        let mut ambiguous = 0;
        for agent in &snapshot.agents {
            if agent.pane_id.is_empty() {
                // An absent id names nothing: it is never filled from a
                // neighbouring listing or guessed.
                unidentified += 1;
            } else if listings
                .get(agent.pane_id.as_str())
                .copied()
                .is_some_and(|listed| listed > 1)
            {
                // Two entries name one pane, so neither reading is chosen and
                // neither entry gets a row.
                ambiguous += 1;
            } else if let Some(row) = self.row(snapshot, agent, observed_at_ms) {
                rows.push(row);
            } else {
                // The snapshot named a place this row cannot hold.
                unidentified += 1;
            }
        }
        Roster {
            ambiguous,
            attachment: self.attachment.clone(),
            boot: snapshot.boot_id.clone(),
            observed_at_ms,
            revision: snapshot.revision,
            rows,
            unidentified,
        }
    }

    /// One row for `agent`, or `None` when the snapshot names no place for it:
    /// an absent id names nothing and is never guessed.
    fn row(
        &self,
        snapshot: &ClientShellSnapshot,
        agent: &ClientShellAgent,
        observed_at_ms: u64,
    ) -> Option<Observation<SessionKey<H, T, C>, R>> {
        // A snapshot names a pane of this boot; the caller's own terminal
        // identity never appears, because a Herdr 1 pane is not a Core terminal.
        let location: Location<H, T> = Location::herdr(
            self.attachment.host.clone(),
            snapshot.boot_id.as_str(),
            agent.pane_id.as_str(),
        )?;
        let session = SessionKey::new(location, None::<C>)?;
        let source = Source::new(
            snapshot.boot_id.as_str(),
            snapshot.revision,
            agent.state_change_seq,
        )?;
        let report = Report::new(agent.agent_status, observed_at_ms);
        Observation::new(
            session,
            source,
            Reading::Reported(report),
            observed_at_ms,
            Coverage::None,
            None,
        )
    }
}

/// How many listed entries name each pane, so a pane the daemon listed once is
/// told apart from a pane it listed twice. An empty id is left out: it names no
/// pane, so it is unidentified rather than repeated.
pub fn pane_listings(snapshot: &ClientShellSnapshot) -> HashMap<&str, usize> {
    let mut listings: HashMap<&str, usize> = HashMap::new();
    for agent in &snapshot.agents {
        if !agent.pane_id.is_empty() {
            *listings.entry(agent.pane_id.as_str()).or_default() += 1;
        }
    }
    listings
}
