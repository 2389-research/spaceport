// ABOUTME: Names one agent session stably, apart from the connection that read it.
// ABOUTME: Compares a recorded key with a fresh reading and refuses a replacement.
//! Stable identity of one agent session, apart from the connection that read
//! it.
//!
//! Everyone who returns to an agent that is already running reads three
//! different things: the host whose daemon they are talking to, the pane or
//! terminal the agent is shown in, and the provider session the agent itself
//! is holding. Only the last one says which conversation the person was
//! reading. None of the three is the connection: a link starts again over the
//! same daemon, and a pane id is reused by another host, by another boot of
//! the same daemon, and by another agent started in the same pane.
//!
//! A [`SessionKey`] is a [`Location`] — the host, and the place in that host's
//! daemon when the session has one — with an optional conversation the caller
//! identified there. A [`ConnectionGeneration`] is counted beside the key, not
//! inside it, so a recording made in one connection is never mistaken for a
//! reading of another. [`SessionKey::revalidate`] answers how far a fresh
//! reading still agrees with a recorded key: the same conversation, only the
//! same place, or nothing.
//!
//! The conversation identity is the caller's own type. This crate never
//! inspects it, so a caller keeps the real facts it verified rather than a
//! string: the provider and the session id it reported, the process
//! incarnation it matched, or the endpoint and session epoch of a program it
//! started. A herdr-core terminal is the same: [`Place::Core`] carries
//! whatever the caller's store names that terminal by, and this crate learns
//! nothing more about it.
//!
//! What a caller supplies, per route:
//!
//! - A CLI it observed: the provider (agent) name, the provider's own session
//!   id, and — when the observation was verified through a process — the
//!   incarnation it matched. Without a provider and a session id the
//!   conversation is unidentified, and only the place is known.
//! - A program it started or attached to (`sheprd-acp`): the provider, the
//!   endpoint the pane names, and the program's session epoch, which a new
//!   program session changes.
//! - A conversation with no pane of its own: the host it runs on and the
//!   conversation itself. There is no place to fall back to, so a key with
//!   neither is refused rather than guessed.
//!
//! Titles, display names, an agent's reported display name and whatever the
//! daemon last had focused are display only: none of them may enter a key, so
//! a rename can never make a session stale. Workspace and tab ids are route
//! context rather than identity; a focus request still checks them with
//! [`NavigationTarget::exists_in`](crate::navigation::NavigationTarget::exists_in).
//!
//! A herdr-core terminal keeps its [`Place::Core`] when it moves between tabs,
//! so a tab move alone never makes one stale. Its store is the authority: a
//! caller checks the current store still holds that terminal (or follows it to
//! the tab that holds it now) and revalidates in the current connection
//! generation before it navigates or delivers anything.

/// Where a session lives inside one host's daemon.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum Place<T> {
    /// A pane of one Herdr 1 daemon boot. The pane id is only unique inside
    /// that boot, so both are kept.
    Herdr {
        /// The daemon boot the pane id belongs to.
        boot: String,
        /// The daemon's own pane id.
        pane: String,
    },
    /// A terminal in one herdr-core store, named by the caller's own terminal
    /// identity (for example `spaceport_backend::TerminalId`). A terminal
    /// keeps this place when it moves between tabs.
    Core(T),
}

/// Where one agent session lives: the host it was read from, and the place in
/// that host's daemon when the session has one.
///
/// The host is mandatory even for a herdr-core terminal and for a conversation
/// with no pane, because the same terminal and pane ids exist on every host.
/// Name the daemon, not only the machine: two herdr-core stores on one machine
/// reuse terminal ids.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct Location<H, T> {
    host: H,
    place: Option<Place<T>>,
}

impl<H, T> Location<H, T> {
    /// A pane of one Herdr 1 daemon boot on `host`. `None` when the boot or
    /// pane is empty: an absent id names nothing and is never guessed.
    pub fn herdr(host: H, boot: impl Into<String>, pane: impl Into<String>) -> Option<Self> {
        let (boot, pane) = (boot.into(), pane.into());
        (!boot.is_empty() && !pane.is_empty()).then_some(Self {
            host,
            place: Some(Place::Herdr { boot, pane }),
        })
    }

    /// A terminal in one herdr-core store on `host`.
    pub fn core(host: H, terminal: T) -> Self {
        Self {
            host,
            place: Some(Place::Core(terminal)),
        }
    }

    /// A conversation the caller reached on `host` with no pane of its own.
    /// Only the conversation identifies it.
    pub fn unplaced(host: H) -> Self {
        Self { host, place: None }
    }

    pub fn host(&self) -> &H {
        &self.host
    }

    pub fn place(&self) -> Option<&Place<T>> {
        self.place.as_ref()
    }
}

/// The stable identity of one agent session, apart from the connection that
/// read it.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct SessionKey<H, T, C> {
    conversation: Option<C>,
    location: Location<H, T>,
}

impl<H, T, C> SessionKey<H, T, C> {
    /// The key for `location` and the conversation the caller identified
    /// there, or `None` when neither identifies anything: a host alone names
    /// no session.
    pub fn new(location: Location<H, T>, conversation: Option<C>) -> Option<Self> {
        (location.place.is_some() || conversation.is_some()).then_some(Self {
            conversation,
            location,
        })
    }

    pub fn conversation(&self) -> Option<&C> {
        self.conversation.as_ref()
    }

    pub fn location(&self) -> &Location<H, T> {
        &self.location
    }
}

impl<H, T, C> SessionKey<H, T, C>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    /// How `live` compares with this key, which was recorded in `read` and is
    /// compared with a reading from `now`.
    ///
    /// A changed generation makes every recording [`Match::Stale`] until the
    /// place is read again: a counter says how many times the connection that
    /// produced a reading has started, and it is meaningful only inside the
    /// window that counted it. A caller keeps it increasing for a given host so
    /// an old recording can never pass as a new reading.
    pub fn revalidate(
        &self,
        read: ConnectionGeneration,
        live: &Self,
        now: ConnectionGeneration,
    ) -> Match {
        if read != now || self.location != live.location {
            return Match::Stale;
        }
        if self.conversation.is_some() && self.conversation == live.conversation {
            Match::Conversation
        } else if self.location.place().is_some() {
            Match::Terminal
        } else {
            Match::Stale
        }
    }
}

/// How many times one connection has started: the counter a window keeps for
/// the daemon it is attached to. It is not identity and is never compared
/// between clients.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct ConnectionGeneration(u64);

impl ConnectionGeneration {
    /// The generation of a connection that has started `started` times. The
    /// caller's own counter stays the source of that number.
    pub const fn new(started: u64) -> Self {
        Self(started)
    }
}

/// How far a fresh reading still agrees with a recorded session key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    /// The same place and the same identified conversation: prompts, drafts
    /// and answers still belong to it.
    Conversation,
    /// The same place, with no proof the conversation is the same: a
    /// different provider session replaced it, or one of the two readings
    /// never identified one. Navigating to that terminal is all this allows;
    /// the conversation, its drafts and its answers are not carried over.
    Terminal,
    /// Nothing of the older reading may be used.
    Stale,
}
