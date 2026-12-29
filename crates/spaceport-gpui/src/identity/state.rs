// ABOUTME: ID-03's five states: one decision, from plain data, of what the corner may claim.
// ABOUTME: The claim names the state, the one thing to paint, and whether it may animate.

//! One decision decides what the corner may claim (ID-03), so a switch never
//! lies: nothing at all, a neutral `Switching…` tab, an owner's prepared
//! identity, a static `Disconnected` tab, or "Session unknown". Nothing else
//! chooses between them.
//!
//! Everything is read as plain data: the identity switch, the owner the window
//! is focused on, the owner the corner last committed, what the presented frame
//! proves, whether the connection is up, whether that frame is a lost
//! connection's, whether a projection has settled, which surface holds the
//! corner, and the agent the destination hosts. Nothing here reads a window, a
//! clock, a palette or the daemon.
//!
//! The presented frame is the only proof. `Presentation::frame` retains the
//! last `PaneSurfaceFrame` and `Presentation::hold` keeps a lost connection's
//! picture, so the claim follows what the reader is looking at rather than a
//! second ledger. The frame carries no owner, so the caller states the owner it
//! proves and the boot that built it ([`FrameProof`]); a proof from another
//! boot than the connection's own never binds, which is what stops a late frame
//! from a lost connection re-entering [`State::Bound`].
//!
//! The decision, in the order it is taken:
//!
//! 1. [`State::Absent`] — the switch is off, or the window is on no eligible
//!    owner. A parked group and an unsupported view arrive here as no owner
//!    does. Nothing is painted, hit or scheduled.
//! 2. [`State::Held`] — the connection is down, or the picture on screen is a
//!    lost connection's. Every effect stops. The corner defers to whichever
//!    surface holds it and, where it holds it and a picture was up to stand in
//!    for, shows a static tab with no destination.
//! 3. [`State::Bound`] — the presented frame proves the requested owner on this
//!    connection's boot, and the window has prepared that owner's identity: one
//!    value holding its title, host, tab, art and suffix, replaced wholesale.
//! 4. [`State::Unresolved`] — a projection settled and nothing proved the
//!    request: "Session unknown" where an agent is known to exist, and nothing
//!    where none is. The last good label is never borrowed.
//! 5. [`State::Pending`] — focus or owner changed and no matching frame has
//!    arrived: a neutral tab carrying neither the old nor the requested name,
//!    which another surface's corner suppresses.
//!
//! Activity is the agent's (ID-05), so only a working agent may animate, and
//! only in the window the reader is looking at: blocked, done, idle and unknown
//! never do, and neither does a held corner. Nothing here infers progress from
//! output, and the word and the mark stay the sidebar's — this model carries
//! the caller's own status record rather than a second vocabulary — so a
//! metadata change on a proven owner updates in place instead of flashing
//! [`State::Pending`].
//!
//! No word is this module's: a tab kind names what to paint, and the app
//! localizes `Switching…`, `Disconnected` and "Session unknown".

use spaceport_client::protocol::AgentStatus;
use spaceport_settings::Treatment;

use super::allocator::{Allocator, Assignment, Owner};
use super::collision::Suffixes;
use super::hash;
use super::label::Label;
use super::permutation;

/// Which of ID-03's five states the corner is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// Disabled, no eligible agent, a parked group or an unsupported view: the
    /// corner claims nothing, and nothing is scheduled for it.
    Absent,
    /// The displayed pane, the live destination and the prepared owner agree.
    Bound,
    /// A disconnect froze the last picture.
    Held,
    /// Focus or owner changed, and no matching presented frame has arrived.
    Pending,
    /// No reliable association after a projection settled.
    Unresolved,
}

/// The surface holding the corner now: the ones LY-03 reserves, and the
/// identity's own. Any of the reserved ones outranks a [`State::Pending`] or
/// [`State::Held`] claim, so the corner is not painted over while one owns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Corner {
    /// The composition candidate area under the focused caret.
    Composition,
    /// The find controls.
    Find,
    /// The corner is the identity's own.
    Free,
    /// A popup over the terminal area.
    Popup,
    /// The recovery UI of an endpoint that dropped, from `window/reconnecting.rs`.
    Reconnect,
    /// The selected search hit.
    SearchHit,
}

impl Corner {
    /// Whether the identity may paint here: another surface's corner waits.
    fn is_free(self) -> bool {
        self == Self::Free
    }
}

/// The connection the window is on now, as this decision reads it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Connection<'a> {
    /// The boot the current connection reports, when it has reported one. A
    /// connection that reports no boot proves nothing.
    pub(crate) boot_id: Option<&'a str>,
    /// Whether the connection is up.
    pub(crate) connected: bool,
    /// Whether the picture on screen is a lost connection's, as
    /// `Presentation::stale` says.
    pub(crate) stale: bool,
}

impl Connection<'_> {
    /// Whether the picture on screen is a lost connection's: the endpoint is
    /// down, or no frame has replaced the one it left.
    fn is_lost(&self) -> bool {
        !self.connected || self.stale
    }
}

/// What the presented frame proves: the owner of the pane it draws, under the
/// boot that built it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameProof<'a> {
    /// The boot the frame was built under.
    pub(crate) boot_id: &'a str,
    /// The owner of the pane the frame draws.
    pub(crate) owner: &'a Owner,
}

/// One commit's resolved art: which treatment draws it, the owner hash `H`
/// the barcode starts from, and the renderer inputs `R`, `F`, `C`, `E` and
/// `D` once a slot is accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Art {
    /// The owner hash `H`, from the scope and the opaque ID (PRD H-01).
    pub(crate) hash: u32,
    /// The renderer inputs, `None` when the workspace holds every slot.
    pub(crate) inputs: Option<permutation::Inputs>,
    /// The treatment the art is drawn with.
    pub(crate) treatment: Treatment,
}

impl Art {
    /// The art resolved for `owner` in `slot` at `treatment`.
    pub(crate) fn of(owner: &Owner, slot: Option<Assignment>, treatment: Treatment) -> Self {
        Self {
            hash: hash::owner_hash(&owner.scope, &owner.id),
            inputs: slot.map(|assignment| {
                permutation::Inputs::of(&owner.scope, &owner.id, treatment, assignment)
            }),
            treatment,
        }
    }
}

/// One owner's identity as the window prepared it: every part of the mark, so
/// the corner commits them as one value and never one owner's title with
/// another's art (ID-03).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Commit {
    /// The art the owner's treatment resolves to.
    pub(crate) art: Art,
    /// The label ID-01 resolved for this owner.
    pub(crate) label: Label,
    /// The owner every other field belongs to.
    pub(crate) owner: Owner,
    /// The accepted slot whose art the corner draws, `None` when the workspace
    /// holds every slot and the caller keeps its static fallback art.
    pub(crate) slot: Option<Assignment>,
    /// The suffix ID-02 allocated this owner, `None` when its label needs none.
    pub(crate) suffix: Option<String>,
}

impl Commit {
    /// This commit drawn at `treatment`: the same label, owner, slot and
    /// suffix, with its art resolved anew. Nothing is allocated or probed, so a
    /// Settings preview never changes what the window holds.
    pub(crate) fn at_treatment(&self, treatment: Treatment) -> Self {
        Self {
            art: Art::of(&self.owner, self.slot, treatment),
            ..self.clone()
        }
    }
}

/// Everything one decision reads, as plain data: the window supplies each field
/// from what it already holds, and nothing here reads the window.
#[derive(Clone, Debug)]
pub(crate) struct Signals<'a> {
    /// The window is the one the reader is looking at. An inactive window keeps
    /// a static badge.
    pub(crate) active: bool,
    /// The agent record of the focused destination, `None` when it hosts no
    /// agent; an [`AgentStatus::Unknown`] agent is one that will not say.
    pub(crate) agent: Option<AgentStatus>,
    /// The owner the corner last committed its mark to.
    pub(crate) bound: Option<&'a Owner>,
    /// The connection the window is on now.
    pub(crate) connection: Connection<'a>,
    /// Which surface holds the corner now.
    pub(crate) corner: Corner,
    /// The identity switch: whether the corner is drawn at all.
    pub(crate) enabled: bool,
    /// The identity the window prepared for the requested owner.
    pub(crate) prepared: Option<&'a Commit>,
    /// What the frame on screen proves, when it proves anything.
    pub(crate) proof: Option<FrameProof<'a>>,
    /// The owner the window is focused on now.
    pub(crate) requested: Option<&'a Owner>,
    /// A projection has settled since the request, so no matching frame is
    /// still on its way.
    pub(crate) settled: bool,
    /// Whether motion is reduced: the OS setting or the explicit Still mode,
    /// whichever is stricter (AX-02). No state animates then.
    pub(crate) reduce_motion: bool,
}

/// What the corner may claim now: ID-03's state, the one thing it paints, and
/// whether that may animate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Claim<'a> {
    /// Whether the corner may animate (ID-05).
    pub(crate) animates: bool,
    /// What the corner paints, if anything.
    pub(crate) shown: Shown<'a>,
    /// Which of the five states the corner is in.
    pub(crate) state: State,
}

/// The one thing the corner paints: ID-03's visible result for the state it is
/// in, and nothing more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shown<'a> {
    /// The owner's committed identity: its title, host, tab, art and suffix,
    /// every one belonging to `owner`.
    Committed(&'a Commit),
    /// A static `Disconnected` tab with no destination.
    Disconnected,
    /// Nothing at all: no badge, no hit region, no accessible action and no
    /// scheduled artwork.
    Nothing,
    /// A neutral `Switching…` tab, carrying neither the old nor the requested
    /// name.
    Switching,
    /// "Session unknown", because an agent is known to exist.
    Unknown,
}

/// What the corner may claim, from the data one frame of the window holds.
pub(crate) fn claim<'a>(signals: &Signals<'a>) -> Claim<'a> {
    if !signals.enabled {
        return absent();
    }
    let Some(requested) = signals.requested else {
        return absent();
    };
    if signals.connection.is_lost() {
        return held(signals);
    }
    if let Some(commit) = committed(signals, requested) {
        return Claim {
            animates: !signals.reduce_motion
                && signals.active
                && signals.agent == Some(AgentStatus::Working),
            shown: Shown::Committed(commit),
            state: State::Bound,
        };
    }
    if signals.settled && !proves(signals, requested) {
        let shown = match signals.agent {
            Some(_) => Shown::Unknown,
            None => Shown::Nothing,
        };
        return Claim {
            animates: false,
            shown,
            state: State::Unresolved,
        };
    }
    let shown = if signals.corner.is_free() {
        Shown::Switching
    } else {
        Shown::Nothing
    };
    Claim {
        animates: false,
        shown,
        state: State::Pending,
    }
}

/// The corner with nothing to claim: no badge, no hit region, no accessible
/// action and no scheduled artwork.
fn absent<'a>() -> Claim<'a> {
    Claim {
        animates: false,
        shown: Shown::Nothing,
        state: State::Absent,
    }
}

/// The corner while the connection is gone: frozen, deferring to whichever
/// surface holds it, and showing a static destinationless tab where it holds it
/// and a picture was up to stand in for. A corner that never committed a mark
/// and has no frame on screen has no picture to freeze, so it claims nothing
/// rather than naming a destination it never had.
fn held<'a>(signals: &Signals<'a>) -> Claim<'a> {
    let picture = signals.bound.is_some() || signals.proof.is_some();
    let shown = if signals.corner.is_free() && picture {
        Shown::Disconnected
    } else {
        Shown::Nothing
    };
    Claim {
        animates: false,
        shown,
        state: State::Held,
    }
}

/// The commit the window already holds for `owner`, read without allocating: the
/// label `entries` names for it, the suffix the window holds for it and the slot
/// its key was accepted into. A surface that must not perturb the window's own
/// allocation — a toast naming the pane that sent a notice — reads this, and
/// never resolves or allocates for the asking.
pub(crate) fn held_commit(
    owner: &Owner,
    entries: &[(Owner, Label)],
    suffixes: &Suffixes,
    allocator: &Allocator,
    treatment: Treatment,
) -> Option<Commit> {
    let (_, label) = entries.iter().find(|(each, _)| each == owner)?.clone();
    let slot = allocator.assignment(owner);
    Some(Commit {
        art: Art::of(owner, slot, treatment),
        label,
        owner: owner.clone(),
        slot,
        suffix: suffixes.held(owner).map(str::to_owned),
    })
}

/// The commit the corner may show for `requested`: the identity prepared for
/// this very owner, once the frame on screen proves it draws that owner's pane.
fn committed<'a>(signals: &Signals<'a>, requested: &Owner) -> Option<&'a Commit> {
    let commit = signals
        .prepared
        .filter(|commit| &commit.owner == requested)?;
    proves(signals, requested).then_some(commit)
}

/// Whether the frame on screen proves it draws `requested`'s pane, built by the
/// boot of the connection the window is on. A proof from another boot, or a
/// connection that reports none, proves nothing.
fn proves(signals: &Signals<'_>, requested: &Owner) -> bool {
    let (Some(proof), Some(boot)) = (signals.proof, signals.connection.boot_id) else {
        return false;
    };
    proof.owner == requested && proof.boot_id == boot
}
