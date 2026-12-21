//! Remote ports this window forwards to this machine, each through its own
//! SSH child, keyed by the SSH target, remote address and port. A forward
//! started by hand from the host menu or `spaceport ports forward` stays
//! `Ended` with its reason until dismissed or restarted; one started by
//! clicking a listed port's chip keeps its preferred local port and ends when
//! the port stops being listed or its SSH child exits. The UI thread only starts and stops forwards
//! and takes their reports on later ticks. Nothing reconnects. Ports are named
//! by the caller, never discovered here.

mod error;

pub(crate) use error::Error;

use crate::{
    Result,
    listening_ports::{
        Key,
        tunnel::{Attempt, Tunnel},
    },
};
use spaceport_client::{ForwardEvent, PortForward};
use std::num::NonZeroU16;

/// A window keeps at most this many live forwards (hand-started or listed);
/// a reopening listed attempt can briefly hold its old child beside the new
/// one.
const LIMIT: usize = 32;

/// Where a forward came from, which decides what shows and what ends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    /// Started by hand from the host menu or `spaceport ports forward`; shown
    /// in those lists and stays ended until dismissed or restarted.
    Manual,
    /// Started by clicking a listed port's chip; ends when the port stops
    /// being listed at the address it dials or its SSH child exits.
    Listed,
}

/// What [`PortForwards::start`] left for its caller.
#[derive(Debug)]
pub(crate) struct Started {
    /// The local port a listed attempt prefers, chosen when it begins. A
    /// hand-started forward picks its own port on its worker thread.
    preferred: Option<u16>,
}

impl Started {
    /// The local port a listed attempt prefers, when one began.
    pub(crate) fn preferred(&self) -> Option<u16> {
        self.preferred
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// SSH is connecting; the local port is not chosen or not listening yet.
    Starting,
    Listening {
        local_port: u16,
    },
    /// Why it ended, for display. The entry stays until dismissed or restarted.
    Ended(String),
}

pub(crate) struct Forward {
    key: Key,
    origin: Origin,
    state: State,
    /// The local port a listed forward last held, preferred when its port is
    /// clicked again or reopened.
    remembered: Option<u16>,
    /// A hand-started forward's SSH child. None once ended, and in tests.
    handle: Option<PortForward>,
    /// A listed tunnel's live child, once SSH reported it ready.
    tunnel: Option<Tunnel>,
    /// A listed tunnel's connecting child, which cancels it.
    attempt: Option<Attempt>,
}

impl Forward {
    pub fn remote_port(&self) -> NonZeroU16 {
        debug_assert_ne!(
            self.key.port, 0,
            "a forward key always holds a non-zero port"
        );
        NonZeroU16::new(self.key.port).unwrap_or(NonZeroU16::MIN)
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// The page to open for a listening forward. The address, not
    /// `localhost`: SSH listens on IPv4 loopback only, and a browser trying
    /// `::1` first would reach whatever else listens there.
    pub fn url(&self) -> Option<crate::browser::WebUrl> {
        let State::Listening { local_port } = self.state else {
            return None;
        };
        let address = spaceport_menu::host::forwards::address(local_port);
        crate::browser::WebUrl::try_from(address.as_str()).ok()
    }

    /// Whether the forward holds a child or an attempt.
    fn is_live(&self) -> bool {
        match self.origin {
            Origin::Manual => !matches!(self.state, State::Ended(_)),
            Origin::Listed => self.attempt.is_some() || self.tunnel.is_some(),
        }
    }

    /// Whether a hand-started forward's SSH still runs; a missing handle
    /// counts as running only in tests that drive the state by hand.
    fn alive(&self) -> bool {
        self.handle
            .as_ref()
            .map(PortForward::alive)
            .unwrap_or(cfg!(test))
    }

    /// What a click on this forward's remote port can use of it. A listening
    /// forward counts only while its SSH still runs: once that exits, another
    /// process may take the local port before the worker's report arrives.
    fn reuse(&self) -> Option<Reuse> {
        // A listening forward always holds its handle, except one driven by
        // hand in tests. Outside tests a missing handle proves nothing about
        // the local port, so it is not reused.
        let alive = self.handle.as_ref().map(PortForward::alive);
        reuse_of(&self.state, alive, cfg!(test))
    }

    /// Applies one worker report, returning what the user should be told.
    fn apply(&mut self, event: ForwardEvent) -> Notice {
        let remote_port = self.key.port;
        match event {
            ForwardEvent::Listening { local_port } => {
                self.state = State::Listening { local_port };
                Notice::Listening {
                    remote_port,
                    local_port,
                }
            }
            ForwardEvent::Ended(error) => {
                self.handle = None;
                let reason = display(&error);
                self.state = State::Ended(reason.clone());
                Notice::Ended {
                    remote_port,
                    reason,
                }
            }
        }
    }
}

/// What a forward in `state` offers a click on its remote port. `alive` is
/// whether its SSH still runs, `None` when it has no handle; `handleless` is
/// what a missing handle counts as.
fn reuse_of(state: &State, alive: Option<bool>, handleless: bool) -> Option<Reuse> {
    match *state {
        State::Starting => Some(Reuse::Starting),
        State::Listening { local_port } if alive.unwrap_or(handleless) => {
            Some(Reuse::Listening { local_port })
        }
        State::Listening { .. } | State::Ended(_) => None,
    }
}

/// A listed forward that ended is hidden from the hand-started lists, so it
/// carries no displayed reason.
fn listed_ended() -> State {
    State::Ended(String::new())
}

/// The display boundary: the message, then each cause.
fn display(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// A forward already running for a remote port someone asks to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reuse {
    /// SSH is still connecting; its page cannot open yet.
    Starting,
    Listening {
        local_port: u16,
    },
}

/// A change the user did not just ask for, worth a flash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Notice {
    Listening { remote_port: u16, local_port: u16 },
    Ended { remote_port: u16, reason: String },
}

impl Notice {
    pub fn text(&self) -> String {
        match self {
            Self::Listening {
                remote_port,
                local_port,
            } => format!("Forwarding port {remote_port} to 127.0.0.1:{local_port}"),
            Self::Ended {
                remote_port,
                reason,
            } => format!("Port {remote_port} forward ended: {reason}"),
        }
    }
}

#[derive(Default)]
pub(crate) struct PortForwards {
    forwards: Vec<Forward>,
}

impl PortForwards {
    /// The hand-started forwards of `target`, for the host menu and `ports`.
    pub fn for_host<'a>(&'a self, target: &'a str) -> impl Iterator<Item = &'a Forward> + 'a {
        self.forwards
            .iter()
            .filter(move |forward| forward.origin == Origin::Manual && forward.key.target == target)
    }

    /// The running hand-started forward of `remote_port` on `target`'s
    /// localhost, for a caller that would otherwise start an SSH child of its
    /// own for it.
    pub fn reuse(&self, target: &str, remote_port: u16) -> Option<Reuse> {
        self.for_host(target)
            .find(|forward| forward.key.port == remote_port)
            .and_then(Forward::reuse)
    }

    /// Starts forwarding `key` from `origin`. A live hand-started forward or
    /// an already-opening listed attempt of the same key is refused, so no
    /// port gets a second SSH child; an ended or dead one is replaced. A
    /// listed attempt returns the local port it prefers.
    pub(crate) fn start(&mut self, key: &Key, origin: Origin) -> Result<Started> {
        let remote_port = NonZeroU16::new(key.port).ok_or(Error::Port)?;
        match origin {
            Origin::Manual => {
                self.insert(key, || {
                    PortForward::start(&key.target, remote_port).map_err(crate::Error::from)
                })?;
                Ok(Started { preferred: None })
            }
            Origin::Listed => self.begin_listed(key, remote_port),
        }
    }

    fn insert(&mut self, key: &Key, start: impl FnOnce() -> Result<PortForward>) -> Result<()> {
        let remote_port = NonZeroU16::new(key.port).ok_or(Error::Port)?;
        if self
            .forwards
            .iter()
            .any(|forward| forward.key == *key && forward.is_live())
        {
            return Err(Error::Duplicate(remote_port.get()).into());
        }
        self.forwards.retain(|forward| forward.key != *key);
        if self.running_count() >= LIMIT {
            return Err(Error::Limit(LIMIT).into());
        }
        let handle = start()?;
        self.forwards.push(Forward {
            key: key.clone(),
            origin: Origin::Manual,
            state: State::Starting,
            remembered: None,
            handle: Some(handle),
            tunnel: None,
            attempt: None,
        });
        Ok(())
    }

    /// Begins a listed tunnel attempt. A retry may keep an existing open
    /// tunnel until its replacement succeeds.
    fn begin_listed(&mut self, key: &Key, remote_port: NonZeroU16) -> Result<Started> {
        let blocked = self.forwards.iter().any(|forward| {
            forward.key == *key
                && match forward.origin {
                    Origin::Manual => {
                        matches!(forward.state, State::Starting)
                            || matches!(forward.state, State::Listening { .. }) && forward.alive()
                    }
                    Origin::Listed => forward.attempt.is_some(),
                }
        });
        if blocked {
            return Err(Error::Duplicate(remote_port.get()).into());
        }
        // One key holds one forward; a listed attempt replaces an ended or
        // dead hand-started forward of the same key, but only once the cap
        // admits the attempt, so a refused click leaves that row as it was.
        let replaced = |forward: &Forward| forward.key == *key && forward.origin == Origin::Manual;
        let live = self
            .forwards
            .iter()
            .filter(|forward| !replaced(forward) && forward.is_live())
            .count();
        if live >= LIMIT {
            return Err(Error::Limit(LIMIT).into());
        }
        self.forwards.retain(|forward| !replaced(forward));
        let remembered = self
            .listed_index(key)
            .and_then(|index| self.forwards[index].remembered);
        let preferred = remembered.or_else(|| {
            NonZeroU16::new(key.port)
                .map(spaceport_client::preferred_local_port)
                .filter(|port| {
                    !self.forwards.iter().any(|forward| {
                        forward.origin == Origin::Listed
                            && forward.key != *key
                            && forward.remembered == Some(*port)
                    })
                })
        });
        match self.listed_index(key) {
            Some(index) => {
                let forward = &mut self.forwards[index];
                forward.attempt = Some(Attempt::default());
                if forward.tunnel.is_none() {
                    forward.state = State::Starting;
                }
            }
            None => self.forwards.push(Forward {
                key: key.clone(),
                origin: Origin::Listed,
                state: State::Starting,
                remembered: None,
                handle: None,
                tunnel: None,
                attempt: Some(Attempt::default()),
            }),
        }
        Ok(Started { preferred })
    }

    fn listed_index(&self, key: &Key) -> Option<usize> {
        self.forwards
            .iter()
            .position(|forward| forward.origin == Origin::Listed && forward.key == *key)
    }

    fn listed_entry(&self, key: &Key) -> Option<&Forward> {
        self.forwards
            .iter()
            .find(|forward| forward.origin == Origin::Listed && forward.key == *key)
    }

    fn running_count(&self) -> usize {
        self.forwards
            .iter()
            .filter(|forward| forward.is_live())
            .count()
    }

    /// The local port of a live listed tunnel to `key`; a dead one is dropped.
    pub(crate) fn local_listed(&mut self, key: &Key) -> Option<u16> {
        let index = self.listed_index(key)?;
        let forward = &mut self.forwards[index];
        if forward
            .tunnel
            .as_ref()
            .is_some_and(|tunnel| !tunnel.alive())
        {
            forward.tunnel = None;
            forward.state = if forward.attempt.is_some() {
                State::Starting
            } else {
                listed_ended()
            };
        }
        let local = forward
            .tunnel
            .as_ref()
            .filter(|tunnel| tunnel.alive())
            .map(Tunnel::local);
        self.prune_listed_idle();
        local
    }

    /// The local port of a live listed tunnel, without changing its lifecycle.
    pub(crate) fn live_listed(&self, key: &Key) -> Option<u16> {
        self.listed_entry(key)?
            .tunnel
            .as_ref()
            .filter(|tunnel| tunnel.alive())
            .map(Tunnel::local)
    }

    /// Whether a listed tunnel is open. Dead children are pruned on the next
    /// scan.
    pub(crate) fn is_open_listed(&self, key: &Key) -> bool {
        self.listed_entry(key)
            .is_some_and(|forward| forward.tunnel.is_some())
    }

    /// The handle on the listed attempt [`PortForwards::start`] began for
    /// `key`.
    pub(crate) fn attempt_listed(&self, key: &Key) -> Option<Attempt> {
        self.listed_entry(key)?.attempt.clone()
    }

    /// Accepts only the current listed attempt's result. Stale tunnels are
    /// dropped.
    pub(crate) fn finish_listed(
        &mut self,
        key: &Key,
        attempt: &Attempt,
        tunnel: Tunnel,
    ) -> Option<u16> {
        let index = self.listed_index(key)?;
        let forward = &mut self.forwards[index];
        if !forward
            .attempt
            .as_ref()
            .is_some_and(|current| current.same(attempt))
        {
            return None;
        }
        let local = tunnel.local();
        forward.attempt = None;
        forward.tunnel = Some(tunnel);
        forward.state = State::Listening { local_port: local };
        forward.remembered = Some(local);
        // A page left on an old address must not acquire another server.
        for other in &mut self.forwards {
            if other.origin == Origin::Listed
                && other.key != *key
                && other.remembered == Some(local)
            {
                other.remembered = None;
            }
        }
        self.prune_listed_idle();
        Some(local)
    }

    /// Reports a listed failure only while that exact attempt is still wanted.
    pub(crate) fn fail_listed(&mut self, key: &Key, attempt: &Attempt) -> bool {
        let Some(index) = self.listed_index(key) else {
            return false;
        };
        let forward = &mut self.forwards[index];
        if !forward
            .attempt
            .as_ref()
            .is_some_and(|current| current.same(attempt))
        {
            return false;
        }
        forward.attempt = None;
        forward.state = match &forward.tunnel {
            Some(tunnel) => State::Listening {
                local_port: tunnel.local(),
            },
            None => listed_ended(),
        };
        self.prune_listed_idle();
        true
    }

    /// Cancels a listed port's activity while keeping its remembered local
    /// port. Dropping the tunnel kills SSH.
    pub(crate) fn close_listed(&mut self, key: &Key) -> bool {
        let Some(index) = self.listed_index(key) else {
            return false;
        };
        let forward = &mut self.forwards[index];
        if !forward.is_live() {
            return false;
        }
        if let Some(attempt) = forward.attempt.take() {
            attempt.cancel();
        }
        forward.tunnel = None;
        forward.state = listed_ended();
        self.prune_listed_idle();
        true
    }

    /// Drops unlisted listed ports and dead tunnels. Returns whether an open
    /// tunnel went away, so callers redraw the close button only when needed.
    pub(crate) fn retain_listed(&mut self, mut listening: impl FnMut(&Key) -> bool) -> bool {
        let before = self.listed_open_count();
        let mut kept = Vec::with_capacity(self.forwards.len());
        for mut forward in self.forwards.drain(..) {
            if forward.origin == Origin::Manual {
                kept.push(forward);
                continue;
            }
            if !listening(&forward.key) {
                if let Some(attempt) = forward.attempt.take() {
                    attempt.cancel();
                }
                continue;
            }
            if forward
                .tunnel
                .as_ref()
                .is_some_and(|tunnel| !tunnel.alive())
            {
                forward.tunnel = None;
                forward.state = if forward.attempt.is_some() {
                    State::Starting
                } else {
                    listed_ended()
                };
            }
            if forward.is_live() || forward.remembered.is_some() {
                kept.push(forward);
            }
        }
        self.forwards = kept;
        self.listed_open_count() != before
    }

    /// Cancels every listed attempt and drops listed tunnels without waiting
    /// for children, keeping hand-started forwards.
    pub(crate) fn close_all_listed(&mut self) {
        for forward in &mut self.forwards {
            if forward.origin == Origin::Listed
                && let Some(attempt) = forward.attempt.take()
            {
                attempt.cancel();
            }
        }
        self.forwards
            .retain(|forward| forward.origin == Origin::Manual);
    }

    fn listed_open_count(&self) -> usize {
        self.forwards
            .iter()
            .filter(|forward| forward.origin == Origin::Listed && forward.tunnel.is_some())
            .count()
    }

    /// Drops listed entries with neither a child nor a remembered local port.
    fn prune_listed_idle(&mut self) {
        self.forwards.retain(|forward| {
            forward.origin == Origin::Manual || forward.is_live() || forward.remembered.is_some()
        });
    }

    /// Stops a hand-started forward, or dismisses an ended one. Dropping it
    /// kills SSH.
    pub fn stop(&mut self, target: &str, remote_port: NonZeroU16) -> bool {
        let before = self.forwards.len();
        self.forwards.retain(|forward| {
            !(forward.origin == Origin::Manual
                && forward.key.target == target
                && forward.key.port == remote_port.get())
        });
        self.forwards.len() != before
    }

    /// Stops forwards of hosts `keep` rejects, both hand-started and listed.
    /// Returns whether any stopped.
    pub fn retain_hosts(&mut self, keep: impl Fn(&str) -> bool) -> bool {
        let before = self.forwards.len();
        for forward in &mut self.forwards {
            if !keep(&forward.key.target)
                && let Some(attempt) = forward.attempt.take()
            {
                attempt.cancel();
            }
        }
        self.forwards.retain(|forward| keep(&forward.key.target));
        self.forwards.len() != before
    }

    /// Kills every child at once, without waiting for any.
    pub fn stop_all(&mut self) {
        for forward in &mut self.forwards {
            if let Some(attempt) = forward.attempt.take() {
                attempt.cancel();
            }
        }
        self.forwards.clear();
    }

    /// A forward driven by hand, as its worker's reports would drive it.
    #[cfg(test)]
    pub fn fixture(&mut self, target: &str, remote_port: u16, state: State) {
        let key = Key {
            target: target.into(),
            address: None,
            port: remote_port,
        };
        self.forwards.retain(|forward| forward.key != key);
        self.forwards.push(Forward {
            key,
            origin: Origin::Manual,
            state,
            remembered: None,
            handle: None,
            tunnel: None,
            attempt: None,
        });
    }

    /// A listed tunnel around an existing child, standing in for a finished
    /// attempt in tests.
    #[cfg(all(test, unix))]
    pub(crate) fn insert_listed(&mut self, key: Key, tunnel: Tunnel) {
        let local = tunnel.local();
        self.forwards.retain(|forward| forward.key != key);
        self.forwards.push(Forward {
            key,
            origin: Origin::Listed,
            state: State::Listening { local_port: local },
            remembered: None,
            handle: None,
            tunnel: Some(tunnel),
            attempt: None,
        });
    }

    #[cfg(all(test, unix))]
    pub(crate) fn listed_len(&self) -> usize {
        self.listed_open_count()
    }

    /// Takes the workers' reports, oldest first.
    pub fn poll(&mut self) -> Vec<Notice> {
        let mut notices = Vec::new();
        for forward in &mut self.forwards {
            if forward.origin != Origin::Manual {
                continue;
            }
            while let Some(event) = forward.handle.as_ref().and_then(PortForward::try_event) {
                notices.push(forward.apply(event));
            }
        }
        notices
    }
}

impl Drop for PortForwards {
    /// A window that goes away takes its connecting tunnels with it.
    fn drop(&mut self) {
        for forward in &mut self.forwards {
            if let Some(attempt) = forward.attempt.take() {
                attempt.cancel();
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
