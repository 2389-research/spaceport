// ABOUTME: Resolves the Briefing row a person selected against the roster in hand.
// ABOUTME: Refuses a selection no single row names, by its exact stable key.
//! The row a person has selected in Briefing, resolved again whenever the
//! roster is replaced whole.
//!
//! A caller outside this window names a pane instead ([`Selection::of_pane`]),
//! because the host and daemon boot a row's key carries are its reading's to
//! supply rather than the caller's to know. Both are selections of one session:
//! what is reported about either is resolved against the same reading, by the
//! same six refusals.
//!
//! A person selects a session, never a place in the list. The roster is ordered
//! by what the daemon last reported and replaced whole on every newer revision,
//! so a row's index points at whichever session landed there next; a
//! [`Selection`] keeps one [`Key`] — the host, the daemon boot and the pane that
//! session was listed in — and nothing about where its row was drawn.
//!
//! **One key, read exactly.** [`Selection::resolve`] answers the one row of the
//! roster in hand whose key is exactly this one, or why no single row is this
//! session. It never settles for a row that matches a pane id alone: the key
//! carries the daemon boot, because a pane id is reused by another daemon boot,
//! by another agent started in the same pane, and by another host. A refusal
//! doesn't clear the selection either: it still names the session the person
//! picked, so a window keeps it instead of selecting whatever row is nearest.
//!
//! **The connection generation is not part of it.** A link starts again over the
//! same daemon, and the daemon's boot — which the key does carry — is what makes
//! a pane id mean one session, so a selection survives a reconnect to the roster
//! that names it. A daemon restart changes the boot and so leaves every
//! selection [`Refusal::Missing`]. Whether a recording made in one connection may
//! be revalidated in another belongs to
//! `spaceport_client::session_key::SessionKey::revalidate`, and what a *left*
//! visit restores belongs to `spaceport_client::briefing_return`; this model
//! decides only which row of the roster in hand is the selected session.
//!
//! **Six different refusals.** A window says what changed and asks for a fresh
//! choice; it never shows or acts on a substitute row. No reading yet is not the
//! same fact as a reading that lists nothing, a reading that lists sessions it
//! cannot identify is not the same as either, and none of them is the same as a
//! reading that lists other sessions without this one, so stating one as another
//! would claim the daemon said something it did not.
//!
//! Resolving changes nothing: it selects no other row, focuses and attaches to
//! no terminal, reads no clock and asks no daemon. What a window does with the
//! answer, and the words it shows a refusal in, belong to the window.

use super::{Held, Roster, Unnamed};
use spaceport_client::{
    ConnectTarget,
    briefing_observation::Observation,
    session_key::{Place, SessionKey},
};

/// The stable identity of one session in this window's Briefing roster: the
/// host, the daemon boot and the pane that session was listed in.
#[allow(
    dead_code,
    reason = "2026-12-15: the window that records a key from a selected row is #752's next slice"
)]
pub(crate) type Key = SessionKey<ConnectTarget, Unnamed, Unnamed>;

/// One row of this window's Briefing roster, as the selection reads it.
#[allow(
    dead_code,
    reason = "2026-12-15: the window that resolves its selection to a row is #752's next slice"
)]
pub(crate) type Row = Observation<Key, Unnamed>;

/// The Briefing row a person selected, kept apart from the row it was drawn in.
#[allow(
    dead_code,
    reason = "2026-12-15: the window that holds a selection is #752's next slice"
)]
#[derive(Clone, Debug)]
pub(crate) struct Selection {
    key: Key,
}

#[allow(
    dead_code,
    reason = "2026-12-15: the window that resolves its selection is #752's next slice"
)]
impl Selection {
    /// The selection of the one session `key` names.
    pub(crate) fn new(key: Key) -> Self {
        Self { key }
    }

    /// The session this selection names, whatever the roster now holds.
    pub(crate) fn key(&self) -> &Key {
        &self.key
    }

    /// The row of `roster` that is exactly this session, or why there is none.
    ///
    /// The roster is read as it stands, so asking twice without a new reading
    /// answers the same row.
    pub(crate) fn resolve<'a>(&self, roster: &'a Roster) -> Result<&'a Row, Refusal> {
        let Some(held) = roster.held() else {
            // Nothing has been said about this connection yet, so the selection
            // is not refused for being gone.
            return Err(Refusal::Unavailable);
        };
        if held.attachment().host() != self.key.location().host() {
            // A pane id exists on every host, so no row of this roster is this
            // session however alike the two ids look.
            return Err(Refusal::WrongHost);
        }
        if held.rows().is_empty() {
            // A reading that listed entries but made no row of any of them did
            // not say the list is empty: an entry that named no place and a
            // pane the daemon listed twice both identify no single row.
            return Err(if held.ambiguous() > 0 || held.unidentified() > 0 {
                Refusal::Unidentified
            } else {
                Refusal::Empty
            });
        }
        self.row_named(held.rows())
    }

    /// The selection of the one row of `roster` that names Herdr pane `pane`,
    /// or why no single row is that session.
    ///
    /// A caller outside this window names a pane because the rest of a row's key
    /// — the host and the daemon boot beside the pane — is not something it
    /// holds. Both come from the reading in hand, so the pane is resolved here
    /// and never against another window's, another host's or another connection's
    /// rows: the key this answers carries the boot and host that reading was
    /// taken from. A reading that lists the pane twice names no single session
    /// ([`Refusal::Duplicate`]), and one that has not arrived names none at all
    /// ([`Refusal::Unavailable`]).
    pub(crate) fn of_pane(roster: &Roster, pane: &str) -> Result<Self, Refusal> {
        let Some(held) = roster.held() else {
            return Err(Refusal::Unavailable);
        };
        let mut naming = held
            .rows()
            .iter()
            .filter(|row| named_pane(row) == Some(pane));
        let Some(row) = naming.next() else {
            return Err(unlisted(held));
        };
        if naming.next().is_some() {
            // Neither row is chosen, for the reason `row_named` states.
            return Err(Refusal::Duplicate);
        }
        Ok(Self::new(row.session().clone()))
    }

    /// The row of `roster` a Briefing list draws this selection at, or why it
    /// draws none.
    ///
    /// This is [`Self::resolve`] widened by the one fact a list states instead
    /// of a status. A listing the reading could not attribute gets no row, so its
    /// absence cannot prove the session left: a pane the daemon listed twice, or
    /// an entry that named no place, leaves the reading unable to say which
    /// session is gone. A session such a reading no longer names is therefore
    /// [`Refusal::Unidentified`] here rather than [`Refusal::Missing`], so a
    /// list never tells a person their session went away when the daemon may
    /// have listed it twice.
    pub(crate) fn drawn<'a>(&self, roster: &'a Roster) -> Result<&'a Row, Refusal> {
        match self.resolve(roster) {
            Err(Refusal::Missing) if roster.held().is_some_and(|held| held.ambiguous() > 0) => {
                Err(Refusal::Unidentified)
            }
            other => other,
        }
    }

    /// The one row in `rows` whose key is exactly this selection's, or why there
    /// is not exactly one.
    pub(super) fn row_named<'a>(&self, rows: &'a [Row]) -> Result<&'a Row, Refusal> {
        let mut naming = rows.iter().filter(|row| row.session() == &self.key);
        let Some(row) = naming.next() else {
            return Err(Refusal::Missing);
        };
        if naming.next().is_some() {
            // Neither row is chosen: two readings of one session identify no
            // single one of them.
            return Err(Refusal::Duplicate);
        }
        Ok(row)
    }
}

/// The Herdr pane `row` names, or `None` for a row of another place.
fn named_pane(row: &Row) -> Option<&str> {
    match row.session().location().place()? {
        Place::Herdr { pane, .. } => Some(pane.as_str()),
        // A Herdr 1 roster names no Core terminal, so no row is one.
        Place::Core(terminal) => match *terminal {},
    }
}

/// Why no row of `held` names the pane a caller asked about.
///
/// The three facts a list keeps apart are kept apart here for the same reason:
/// a reading that has listed nothing is not one that listed sessions it could
/// not attribute, and neither says the pane went away. A reading that counted a
/// listing it could not attribute may hold this pane in it, so a row its person
/// asked about is [`Refusal::Unidentified`] rather than [`Refusal::Missing`].
fn unlisted(held: &Held) -> Refusal {
    if held.rows().is_empty() {
        return if held.ambiguous() > 0 || held.unidentified() > 0 {
            Refusal::Unidentified
        } else {
            Refusal::Empty
        };
    }
    if held.ambiguous() > 0 {
        return Refusal::Unidentified;
    }
    Refusal::Missing
}

/// Why a selection names no row of the roster in hand.
///
/// A refusal is a decision, not a fault: a window says what changed and asks for
/// a fresh choice rather than showing a substitute row. Its words belong to the
/// window, which localizes them; this module names only the case.
#[allow(
    dead_code,
    reason = "2026-12-15: the window that shows a refusal is #752's next slice"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The roster names this session twice, so neither of its rows is the
    /// selection.
    Duplicate,
    /// The reading listed no session at all, so the roster in hand holds no row
    /// and the person is told the list is empty rather than that the session
    /// they selected went away.
    Empty,
    /// The roster holds rows and none of them names this session: the agent
    /// left, the pane was closed, or the daemon restarted, whose boot the key
    /// names. A pane id reused by that new boot is another session.
    Missing,
    /// No reading has arrived for the connection in hand, so nothing is known
    /// about the selected session yet. A reading that has not arrived cannot
    /// have removed it.
    Unavailable,
    /// The reading listed sessions, but not one of them identifies a row this
    /// window can show: an entry that named no place, or a pane the daemon
    /// listed twice. The daemon did not say the list is empty, so the person is
    /// told it listed sessions that could not be placed, not that none exist.
    Unidentified,
    /// The roster in hand was read from another host than the one this session
    /// was listed on, so no row of it is this session.
    WrongHost,
}
