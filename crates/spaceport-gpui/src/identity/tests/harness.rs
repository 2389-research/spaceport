// ABOUTME: The synthetic two-backend window the slice A acceptance rows drive.
// ABOUTME: Herdr 1 records beside Core addresses, through resolve, bind, measure and display.

//! One window over both backends, with no daemon, no host and no network: the
//! panes it lists are Herdr 1 `ClientShellAgent` records and Core
//! `Terminal.address` records, and every step of slice A runs on them in
//! process.
//!
//! [`Harness::resolve`] is ID-01 and ID-02: each pane's own adapter
//! ([`owner::herdr1`] or [`owner::core`]) names one typed key, ID-01 reads that
//! pane's label and ID-02 allocates the suffix the window holds. It answers the
//! [`Commit`] the window would prepare — the label, the owner, the slot its
//! key's hash accepts and its code — so nothing here decides anything the
//! modules do not. [`Harness::focus`] and [`Harness::present`] are the window's
//! side of ID-03 and ID-04: a focus change advances the request generation and
//! prepares one identity, a presented frame proves which pane the corner may
//! name, and [`Harness::current`] is what a late answer is judged against.
//! [`Harness::claim`] asks the one decision for its state, and
//! [`Harness::placement`] fits the committed identity to the room the pane
//! leaves at either size, giving back the plate, the mark's box and the list.
//!
//! What it deliberately is not:
//!
//! - It holds no window, no GPUI type and no painter. It proves the plate, the
//!   mark's box and the display list a painter is handed, never a pixel:
//!   [`paint`](crate::identity::paint) is proven by `tests/painting.rs` in CI.
//! - It runs no daemon, opens no socket and reads no host. Every record is one
//!   a daemon would send, built here; every width comes from an injected
//!   advance, so no font is shaped and no text system is asked.
//! - It holds no palette, no theme and no clock, because the identity reads
//!   none: a theme change reaches no parameter the harness can see.
//!
//! One limit it records rather than removes: neither wire carries a creation
//! generation, so a daemon that reused one address under one boot would give
//! two panes one key ([`owner::herdr1`]'s own note, #1369). A replaced pane is
//! told apart here because it arrives under a new address on a new connection
//! boot, which is the half a client can prove.
//!
//! A Core terminal's own label rungs are a later slice's. herdr-core's record
//! carries a title and a name, and this harness reads the headline from them
//! and the host word from the endpoint it lists, then drives the key, the slot,
//! the suffix, the display and the measure for real. Herdr 1's labels are read
//! through [`label::Source`] itself, off the sidebar's own snapshot fixture.

use std::collections::BTreeMap;

use super::*;

use crate::sidebar::layout_tests::snapshot;
use allocator::{Allocator, Assignment, Owner, SavedRecord};
use collision::Suffixes;
use display::{Density, Role};
use error::Error;
use label::{Host, Label, Source, Words, compact};
use measure::{Inputs, Placement, Rect, place};
use owner::{CoreKey, Herdr1Key};
use request::{Current, Issued, Requests};
use spaceport_client::protocol::{AgentStatus, ClientShellAgent, ClientShellSnapshot};
use spaceport_core_client::wire::{Terminal, TerminalState};
use state::{Claim, Commit, Connection, Corner, FrameProof, Signals, claim};

/// The words every label here is built from, as the app passes them.
const WORDS: Words<'static> = Words {
    agent: "Agent",
    local: "Local",
    unknown_host: "Unknown host",
};

/// The workspace every listed pane belongs to in these proofs.
const WORKSPACE: &str = "w0";

/// The boot a window's first connection reports.
const FIRST_BOOT: &str = "boot-1";

/// The size every display list here is measured at, in logical pixels.
const TEXT_SIZE: f32 = 12.;

/// Seven logical pixels a character: the injected advance both sizes measure
/// with, so a measured width here is a count of the characters that survived.
fn advance(_role: Role, text: &str, _size: f32) -> f32 {
    // Bidi isolates carry no width in the model, so the fake advance ignores
    // the pair the painter wraps around a host or ordinal.
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * 7.
}

/// One eligible pane the synthetic window lists: the record its own backend
/// carries, and the host word its label reads.
enum Pane {
    /// A Herdr 1 agent pane, read from the record the sidebar paints.
    Herdr1 {
        /// The agent record.
        agent: ClientShellAgent,
        /// The endpoint it runs on, as its rows list it.
        host: Host<'static>,
        /// An explicit short alias the compact name uses instead of initials.
        short: Option<&'static str>,
    },
    /// A Core terminal, read from the record herdr-core sends.
    Core {
        /// The alias of the Core endpoint it reached, which is its host word.
        alias: &'static str,
        /// The Core endpoint's own ID, which its key is scoped to.
        endpoint: &'static str,
        /// An explicit short alias the compact name uses instead of initials.
        short: Option<&'static str>,
        /// The terminal record.
        terminal: Terminal,
    },
}

impl Pane {
    /// The typed key this pane's own backend resolves (ID-01): a Herdr 1 pane
    /// goes through [`owner::herdr1`] and a Core terminal through
    /// [`owner::core`], and neither key converts into the other.
    fn key(&self) -> Key {
        match self {
            Self::Herdr1 { agent, host, .. } => Key::Herdr1(owner::herdr1(host.endpoint_id, agent)),
            Self::Core {
                endpoint, terminal, ..
            } => Key::Core(owner::core(endpoint, WORKSPACE, &terminal.address)),
        }
    }
}

/// The two typed owner keys, side by side and never converted into one another.
enum Key {
    /// One Core terminal's key.
    Core(CoreKey),
    /// One Herdr 1 agent's key.
    Herdr1(Herdr1Key),
}

impl Key {
    /// The owner this key names.
    fn owner(&self) -> &Owner {
        match self {
            Self::Core(key) => key.owner(),
            Self::Herdr1(key) => key.owner(),
        }
    }
}

/// One synthetic window over both backends, holding the corner's own state.
pub(super) struct Harness {
    /// Whether the window is the one the reader is looking at.
    pub(super) active: bool,
    /// The agent the focused destination hosts.
    pub(super) agent: Option<AgentStatus>,
    /// Which surface holds the corner now.
    pub(super) corner: Corner,
    /// Whether the identity switch is on.
    pub(super) enabled: bool,
    /// Whether motion is reduced (AX-02).
    pub(super) reduce_motion: bool,
    /// Whether a projection has settled since the request.
    pub(super) settled: bool,
    /// Whether the picture on screen is a lost connection's.
    pub(super) stale: bool,
    /// The pane's usable content bounds.
    pub(super) usable: Rect,
    /// The owner the corner last committed its mark to.
    bound: Option<Owner>,
    /// The boot the current connection reports.
    boot: String,
    /// Whether the connection is up.
    connected: bool,
    /// The owner and the boot the presented frame proves, when one does.
    frame: Option<(String, Owner)>,
    /// Every eligible pane the window holds, in the order it lists them.
    panes: Vec<Pane>,
    /// The identity the window prepared for the owner it requested.
    prepared: Option<Commit>,
    /// The owner the window is focused on now.
    requested: Option<Owner>,
    /// The window's local request generation.
    requests: Requests,
    /// One workspace's accepted slots.
    slots: Allocator,
    /// The snapshot the Herdr 1 rows are painted from.
    snapshot: ClientShellSnapshot,
    /// The window's allocated suffixes.
    suffixes: Suffixes,
}

impl Harness {
    /// A window that lists no pane, with the identity switched on, a working
    /// agent and its connection up on [`FIRST_BOOT`].
    pub(super) fn new() -> Self {
        Self {
            active: true,
            agent: Some(AgentStatus::Working),
            bound: None,
            boot: FIRST_BOOT.to_owned(),
            connected: true,
            corner: Corner::Free,
            enabled: true,
            frame: None,
            panes: Vec::new(),
            prepared: None,
            reduce_motion: false,
            requested: None,
            requests: Requests::new(),
            settled: false,
            slots: Allocator::new(),
            snapshot: snapshot(1),
            stale: false,
            suffixes: Suffixes::new(),
            usable: Rect::new(0., 0., 800., 600.),
        }
    }

    /// Lists Herdr 1's agent pane `pane_id` in tab `tab_id` of the first
    /// workspace: titled `title`, run on the endpoint `endpoint`, whose rows
    /// read `alias`. Answers the index the pane is listed at.
    pub(super) fn add_herdr1(
        &mut self,
        endpoint: &'static str,
        alias: &'static str,
        title: &str,
        pane_id: &str,
        tab_id: &str,
    ) -> usize {
        let agent = ClientShellAgent {
            display_agent: Some("Claude Code".to_owned()),
            name: Some("claude".to_owned()),
            pane_id: pane_id.to_owned(),
            state_change_seq: 0,
            tab_id: tab_id.to_owned(),
            title: Some(title.to_owned()),
            workspace_id: WORKSPACE.to_owned(),
            ..self.snapshot.agents[0].clone()
        };
        self.panes.push(Pane::Herdr1 {
            agent,
            host: Host {
                alias: Some(alias),
                endpoint_id: endpoint,
                local: false,
                machine: None,
            },
            short: None,
        });
        self.panes.len() - 1
    }

    /// Lists Core's terminal at `address` on the Core endpoint `endpoint`:
    /// titled `title`, whose badge reads the endpoint's `alias`. Answers the
    /// index the pane is listed at.
    pub(super) fn add_core(
        &mut self,
        endpoint: &'static str,
        alias: &'static str,
        address: &str,
        title: &str,
    ) -> usize {
        self.panes.push(Pane::Core {
            alias,
            endpoint,
            short: None,
            terminal: core_terminal(address, Some(title)),
        });
        self.panes.len() - 1
    }

    /// Removes the pane at `index`, retiring its owner: its slot is freed and
    /// every survivor keeps the slot it holds (PRD H-06). Answers whether the
    /// owner held a slot.
    pub(super) fn remove(&mut self, index: usize) -> bool {
        let owner = self.owner(index);
        self.panes.remove(index);
        self.slots.retire(&owner)
    }

    /// The indexes every listed pane is at, in the order the window holds them.
    pub(super) fn all(&self) -> Vec<usize> {
        (0..self.panes.len()).collect()
    }

    /// The owner the pane at `index` names.
    pub(super) fn owner(&self, index: usize) -> Owner {
        self.panes[index].key().owner().clone()
    }

    /// Resolves the panes `listed` names, in that order: each label ID-01 reads,
    /// the suffix ID-02 allocates it and the slot its key's hash accepts, as the
    /// commit the window prepares (ID-01 through ID-03).
    pub(super) fn resolve(&mut self, listed: &[usize]) -> Vec<Commit> {
        let entries: Vec<(Owner, Label)> = listed
            .iter()
            .map(|&index| (self.owner(index), self.label(index)))
            .collect();
        let codes = self.suffixes.resolve(&entries);
        entries
            .into_iter()
            .zip(codes)
            .map(|((owner, label), suffix)| {
                let slot = self.slots.allocate(&owner);
                Commit {
                    art: state::Art::of(&owner, slot, spaceport_settings::Treatment::CALLSIGN),
                    label,
                    owner: owner.clone(),
                    slot,
                    suffix,
                }
            })
            .collect()
    }

    /// The commit the window prepares for `owner`, resolving every listed pane
    /// first so ID-02 sees the whole window.
    pub(super) fn commit_for(&mut self, owner: &Owner) -> Option<Commit> {
        let listed = self.all();
        self.resolve(&listed)
            .into_iter()
            .find(|commit| &commit.owner == owner)
    }

    /// The address a notice names the pane at `index` by: a Herdr 1 pane's
    /// `pane_id`, or a Core terminal's address.
    pub(super) fn address(&self, index: usize) -> &str {
        match &self.panes[index] {
            Pane::Herdr1 { agent, .. } => &agent.pane_id,
            Pane::Core { terminal, .. } => &terminal.address,
        }
    }

    /// The commit this window already holds for the pane a notice names by its
    /// `pane_id` (Herdr 1) or terminal address (Core), sent under `boot`: read
    /// from the labels, suffixes and slots the window has allocated, allocating
    /// nothing for the asking. `None` where no listed pane has that address or
    /// the notice's boot is not the boot the window is on; a pane the window has
    /// not resolved yet comes back with its label and no slot or suffix, so the
    /// caller keeps its static fallback art.
    pub(super) fn notice_commit(&self, pane_id: &str, boot: &str) -> Option<Commit> {
        if boot != self.boot {
            return None;
        }
        let index = self
            .all()
            .into_iter()
            .find(|&index| self.address(index) == pane_id)?;
        let owner = self.owner(index);
        let entries: Vec<(Owner, Label)> = self
            .all()
            .into_iter()
            .map(|index| (self.owner(index), self.label(index)))
            .collect();
        state::held_commit(
            &owner,
            &entries,
            &self.suffixes,
            &self.slots,
            spaceport_settings::Treatment::CALLSIGN,
        )
    }

    /// The label ID-01 reads for the pane at `index`.
    fn label(&self, index: usize) -> Label {
        match &self.panes[index] {
            Pane::Herdr1 { agent, host, short } => Source {
                agent,
                host: *host,
                short: *short,
                snapshot: &self.snapshot,
                words: WORDS,
            }
            .label(),
            Pane::Core {
                alias,
                short,
                terminal,
                ..
            } => core_label(terminal, alias, *short),
        }
    }

    /// Points the window at `owner`, as a focus change does: the request
    /// generation advances, that owner's identity is prepared, and nothing has
    /// proven the pane yet (ID-03, ID-04). Answers the request the change makes,
    /// `None` when the window already pointed at that owner.
    pub(super) fn focus(&mut self, owner: &Owner) -> Option<Issued> {
        self.requested = Some(owner.clone());
        self.prepare(owner);
        self.requests.focus(&self.boot, Some(owner))
    }

    /// Prepares `owner`'s identity without moving the window: an answer that
    /// arrives for an owner the window has left (ID-04's late art).
    pub(super) fn prepare(&mut self, owner: &Owner) {
        self.prepared = self.commit_for(owner);
    }

    /// Presents the frame that proves it draws `owner`'s pane on the boot the
    /// connection is on, and commits that owner as the corner's last mark
    /// (ID-03).
    pub(super) fn present(&mut self, owner: &Owner) {
        self.bound = Some(owner.clone());
        self.frame = Some((self.boot.clone(), owner.clone()));
    }

    /// Drops the connection: every effect stops and the picture on screen stands
    /// in for the destination (ID-03's `Held`).
    pub(super) fn disconnect(&mut self) {
        self.connected = false;
    }

    /// Connects on `boot`. The frame the lost connection presented stays on
    /// screen and proves nothing, because it was built under the old boot.
    pub(super) fn connect(&mut self, boot: &str) {
        self.boot = boot.to_owned();
        self.connected = true;
        self.stale = false;
    }

    /// What the corner may claim now, from the state this window holds.
    pub(super) fn claim(&self) -> Claim<'_> {
        let proof = self.frame.as_ref().map(|(boot, owner)| FrameProof {
            boot_id: boot.as_str(),
            owner,
        });
        claim(&Signals {
            active: self.active,
            agent: self.agent,
            bound: self.bound.as_ref(),
            connection: Connection {
                boot_id: Some(self.boot.as_str()),
                connected: self.connected,
                stale: self.stale,
            },
            corner: self.corner,
            enabled: self.enabled,
            prepared: self.prepared.as_ref(),
            proof,
            reduce_motion: self.reduce_motion,
            requested: self.requested.as_ref(),
            settled: self.settled,
        })
    }

    /// What every late answer is judged against: the boot, the generation and
    /// the owner the window is on now (ID-04).
    pub(super) fn current(&self) -> Current<'_> {
        Current {
            boot_id: Some(self.boot.as_str()),
            generation: self.requests.generation(),
            owner: self.requested.as_ref(),
        }
    }

    /// Where the committed identity is drawn at `start`: the plate, the mark's
    /// box and the list fitted inside them, or `None` where nothing may be
    /// drawn.
    pub(super) fn placement(&self, start: Density) -> Option<Placement> {
        place(self.prepared.as_ref()?, &self.room(start))
    }

    /// The measure step's inputs for this window at `start`.
    fn room(&self, start: Density) -> Inputs<'_> {
        Inputs {
            advance: &advance,
            obstacles: &[],
            rtl: false,
            start,
            text_size: TEXT_SIZE,
            usable: self.usable,
        }
    }

    /// The text a reader sees for the identity the window prepared: its label
    /// with the code ID-02 allocated it.
    pub(super) fn shown(&self) -> Option<String> {
        let commit = self.prepared.as_ref()?;
        Some(commit.label.shown(commit.suffix.as_deref()))
    }

    /// Renames the pane at `index`, as an explicit pane rename does.
    pub(super) fn rename(&mut self, index: usize, title: &str) {
        match &mut self.panes[index] {
            Pane::Herdr1 { agent, .. } => agent.title = Some(title.to_owned()),
            Pane::Core { terminal, .. } => terminal.title = Some(title.to_owned()),
        }
    }

    /// Renumbers the tab `tab_id` shows, as reordering the tabs does.
    pub(super) fn renumber(&mut self, tab_id: &str, number: usize) {
        if let Some(tab) = self
            .snapshot
            .tabs
            .iter_mut()
            .find(|tab| tab.tab_id == tab_id)
        {
            tab.number = number;
        }
    }

    /// The records to persist for the slots held now, in canonical key order.
    pub(super) fn save(&self) -> Vec<SavedRecord> {
        self.slots.save()
    }

    /// Restores the slots `records` state, in whatever order they come, as a
    /// window's identity map is restored on launch (PRD H-06).
    pub(super) fn restore(&mut self, records: &[SavedRecord]) -> Result<(), Error> {
        self.slots = Allocator::restore(records)?;
        Ok(())
    }

    /// The slot `owner` accepts when the probe starts at `hash` instead of the
    /// one its key derives: the test double for two unequal owners that share
    /// `H`, which the probe keeps apart (PRD H-02).
    pub(super) fn accept_with_hash(&mut self, owner: &Owner, hash: u32) -> Option<Assignment> {
        self.slots.allocate_with_hash(owner, hash)
    }
}

/// The text of the part stating `role` in a measured list, when it draws one.
pub(super) fn part(placement: &Placement, role: Role) -> Option<&str> {
    placement
        .display
        .line
        .iter()
        .find(|part| part.role == role)
        .map(|part| part.text.as_str())
}

/// Herdr-core's record for the terminal at `address`, titled `title`.
fn core_terminal(address: &str, title: Option<&str>) -> Terminal {
    Terminal {
        address: address.to_owned(),
        argv: Vec::new(),
        cols: 80,
        cwd: "/tmp".to_owned(),
        exit_code: None,
        foreground: None,
        keep: false,
        labels: BTreeMap::new(),
        name: None,
        parent: None,
        pid: None,
        reason: None,
        records: Default::default(),
        rows: 24,
        state: TerminalState::Live,
        status: None,
        title: title.map(str::to_owned),
    }
}

/// The label a Core terminal's own record names it with: its title, then the
/// name it was given, else the caller's word for a terminal nothing names. The
/// host word is the alias of the endpoint it reached, and its badge takes a
/// suffix because no sidebar tab numbers a Core terminal (ID-01's Tab row).
fn core_label(terminal: &Terminal, alias: &str, short: Option<&str>) -> Label {
    // The same bounded safe line the Herdr 1 Source applies, so the Core
    // template a later slice copies never shapes raw title bytes.
    let named = terminal
        .title
        .as_deref()
        .or(terminal.name.as_deref())
        .map(|name| {
            spaceport_client::text::safe_text(name, spaceport_sidebar::agents::PANE_CAPTION_LIMIT)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|name| !name.is_empty());
    let (headline, unnamed) = match named {
        Some(name) => (name.to_owned(), false),
        None => (WORDS.agent.to_owned(), true),
    };
    Label {
        compact: compact(&headline, short),
        headline,
        host: alias.to_owned(),
        tab: None,
        unnamed,
    }
}

/// A notice names its pane and the boot it was sent under. The commit the
/// window already holds for that `(pane_id, boot)` is the one the sidebar shows
/// — the same owner, slot, suffix and label — on both backends, read without
/// allocating; before the window resolves its panes the commit has the label
/// and no slot or suffix yet, and a boot it is not on or a pane it does not list
/// reads nothing.
#[test]
fn a_notice_reads_the_commit_the_sidebar_already_holds() {
    let mut window = Harness::new();
    let herdr = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    // A second pane read alike by its own label, so resolving holds a suffix
    // for both and a read that resolved instead of reading would show one.
    window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let core = window.add_core("core-1", "studio", "t7", "Build");
    let herdr_address = window.address(herdr).to_owned();
    let core_address = window.address(core).to_owned();
    let unallocated = window
        .notice_commit(&herdr_address, FIRST_BOOT)
        .expect("the pane's label is read from its record");
    assert!(
        unallocated.slot.is_none() && unallocated.suffix.is_none(),
        "the window has allocated nothing for the pane yet"
    );

    let listed = window.all();
    let commits = window.resolve(&listed);
    let herdr_commit = commits
        .iter()
        .find(|commit| commit.owner == window.owner(herdr))
        .expect("the Herdr 1 pane's own commit");
    assert!(
        herdr_commit.suffix.is_some(),
        "the two alike labels take a code once the window resolves"
    );
    let before = (window.suffixes.count(), window.slots.save().len());
    for (index, commit) in listed.iter().zip(&commits) {
        let notice = window.notice_commit(window.address(*index), FIRST_BOOT);
        assert_eq!(notice.as_ref(), Some(commit), "pane {index}");
    }
    let core_commit = commits
        .iter()
        .find(|commit| commit.owner == window.owner(core))
        .expect("the Core pane's own commit");
    assert_eq!(
        window.notice_commit(&core_address, FIRST_BOOT).as_ref(),
        Some(core_commit),
        "a Core terminal's address names its pane"
    );
    assert_eq!(
        (window.suffixes.count(), window.slots.save().len()),
        before,
        "reading a notice's identity allocated a suffix or a slot"
    );
    assert!(
        window.notice_commit(&herdr_address, "boot-2").is_none(),
        "a notice from another boot named a pane"
    );
    assert!(window.notice_commit("no-such-pane", FIRST_BOOT).is_none());
}
