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

use crate::Result;
use spaceport_client::{ForwardEvent, PortForward};
use std::{net::IpAddr, num::NonZeroU16};

/// A remote port, by the SSH target its host is dialled with.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Key {
    pub target: String,
    /// The one address the server listens on, or None for one listening on
    /// every address or on loopback, which the remote's `localhost` reaches.
    pub address: Option<IpAddr>,
    pub port: u16,
}

impl Key {
    /// The key of a hand-started forward, which dials the target's localhost.
    pub(crate) fn manual(target: &str, port: NonZeroU16) -> Self {
        Self {
            target: target.to_owned(),
            address: None,
            port: port.get(),
        }
    }
}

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
    /// A hand-started forward's SSH child, or a listed tunnel's open child.
    /// None once ended, and in tests.
    handle: Option<PortForward>,
    /// A listed tunnel's connecting child, which cancels it. A retry can hold
    /// one beside its open child.
    attempt: Option<PortForward>,
    #[cfg(test)]
    scripted: Option<Option<u16>>,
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
            Origin::Manual => {
                self.handle.is_some() || (cfg!(test) && !matches!(self.state, State::Ended(_)))
            }
            Origin::Listed => {
                self.attempt.is_some()
                    || self.handle.is_some()
                    || (cfg!(test)
                        && matches!(self.state, State::Starting | State::Listening { .. }))
            }
        }
    }

    /// Whether its SSH child still runs; a missing handle counts as running
    /// only in tests that drive the state by hand.
    fn alive(&self) -> bool {
        self.handle
            .as_ref()
            .map(PortForward::alive)
            .unwrap_or(cfg!(test))
    }

    /// The local port this forward holds while its child runs.
    fn local(&self) -> Option<u16> {
        match self.state {
            State::Listening { local_port } if self.alive() => Some(local_port),
            _ => None,
        }
    }

    /// Whether a listed tunnel's connecting child is still wanted.
    fn is_opening_listed(&self) -> bool {
        self.origin == Origin::Listed
            && (self.attempt.is_some() || {
                #[cfg(test)]
                {
                    self.scripted.is_some()
                }
                #[cfg(not(test))]
                {
                    false
                }
            })
    }

    /// Whether a listed tunnel has an open child.
    fn is_open_listed(&self) -> bool {
        self.origin == Origin::Listed
            && (self.handle.is_some()
                || cfg!(test) && matches!(self.state, State::Listening { .. }))
    }

    /// Applies one hand-started report, returning what the user should be told.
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

    /// Applies one listed attempt's report, keeping an open child until its
    /// replacement succeeds.
    fn apply_listed_attempt(&mut self, event: ForwardEvent) -> ListedUpdate {
        match event {
            ForwardEvent::Listening { local_port } => {
                self.handle = self.attempt.take();
                self.state = State::Listening { local_port };
                self.remembered = Some(local_port);
                ListedUpdate::Listening { local_port }
            }
            ForwardEvent::Ended(error) => {
                self.attempt = None;
                if self.handle.is_none() {
                    self.state = listed_ended();
                }
                ListedUpdate::Failed(error)
            }
        }
    }

    /// Applies the open child's end; a retry, when one is connecting, is left
    /// to take over.
    fn apply_listed_open(&mut self, event: ForwardEvent) {
        if let ForwardEvent::Ended(_) = event {
            self.handle = None;
            self.state = if self.attempt.is_some() {
                State::Starting
            } else {
                listed_ended()
            };
        }
    }
}

enum ListedUpdate {
    Listening { local_port: u16 },
    Failed(spaceport_client::Error),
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

/// What [`PortForwards::poll`] leaves for the window to show or act on.
pub(crate) enum Report {
    /// A hand-started forward's report, worth a flash.
    Notice(Notice),
    /// A listed tunnel opened on `local_port`, for the pages waiting on it.
    ListedListening { key: Key, local_port: u16 },
    /// A listed tunnel failed before opening, for its waiting pages.
    ListedFailed {
        key: Key,
        error: spaceport_client::Error,
    },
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

    /// Starts forwarding `key` from `origin`. A live hand-started forward or
    /// an already-opening listed attempt of the same key is refused, so no
    /// port gets a second SSH child; an ended or dead one is replaced. A
    /// listed attempt returns the local port it prefers.
    pub(crate) fn start(&mut self, key: &Key, origin: Origin) -> Result<()> {
        let remote_port = NonZeroU16::new(key.port).ok_or(Error::Port)?;
        match origin {
            Origin::Manual => {
                self.insert(key, || {
                    PortForward::start(
                        &key.target,
                        remote_port,
                        key.address,
                        Some(spaceport_client::preferred_local_port(remote_port)),
                    )
                    .map_err(crate::Error::from)
                })?;
                Ok(())
            }
            Origin::Listed => {
                let _preferred = self.begin_listed(key, remote_port)?;
                Ok(())
            }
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
            attempt: None,
            #[cfg(test)]
            scripted: None,
        });
        Ok(())
    }

    /// Begins a listed tunnel attempt. A retry may keep an existing open
    /// tunnel until its replacement succeeds.
    fn begin_listed(&mut self, key: &Key, remote_port: NonZeroU16) -> Result<Option<u16>> {
        self.begin_listed_with(key, remote_port, |preferred| {
            PortForward::start(&key.target, remote_port, key.address, preferred)
                .map(Some)
                .map_err(crate::Error::from)
        })
    }

    fn begin_listed_with(
        &mut self,
        key: &Key,
        remote_port: NonZeroU16,
        launch: impl FnOnce(Option<u16>) -> Result<Option<PortForward>>,
    ) -> Result<Option<u16>> {
        let blocked = self.forwards.iter().any(|forward| {
            forward.key == *key
                && match forward.origin {
                    Origin::Manual => {
                        matches!(forward.state, State::Starting)
                            || matches!(forward.state, State::Listening { .. }) && forward.alive()
                    }
                    Origin::Listed => forward.is_opening_listed(),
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
        let attempt = launch(preferred)?;
        self.forwards.retain(|forward| !replaced(forward));
        match self.listed_index(key) {
            Some(index) => {
                let forward = &mut self.forwards[index];
                forward.attempt = attempt;
                if forward.handle.is_none() {
                    forward.state = State::Starting;
                }
            }
            None => self.forwards.push(Forward {
                key: key.clone(),
                origin: Origin::Listed,
                state: State::Starting,
                remembered: None,
                handle: None,
                attempt,
                #[cfg(test)]
                scripted: None,
            }),
        }
        Ok(preferred)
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

    /// The local port any live forward holds for `key`, pruning a dead listed
    /// child. A hand-started dead child is left to its worker's report.
    pub(crate) fn live_local(&mut self, key: &Key) -> Option<u16> {
        let index = self
            .forwards
            .iter()
            .position(|forward| forward.key == *key)?;
        let forward = &self.forwards[index];
        if forward.origin == Origin::Listed
            && matches!(forward.state, State::Listening { .. })
            && !forward.alive()
        {
            let forward = &mut self.forwards[index];
            forward.handle = None;
            forward.state = if forward.attempt.is_some() {
                State::Starting
            } else {
                listed_ended()
            };
            self.prune_listed_idle();
            return None;
        }
        forward.local()
    }

    /// The local port of a live listed tunnel to `key`, without changing its
    /// lifecycle.
    pub(crate) fn live_listed(&self, key: &Key) -> Option<u16> {
        self.listed_entry(key)
            .filter(|forward| forward.origin == Origin::Listed)
            .and_then(Forward::local)
    }

    /// The local port of a live forward, listed or hand-started, to `key`.
    pub(crate) fn local_port(&self, key: &Key) -> Option<u16> {
        self.forwards
            .iter()
            .find(|forward| forward.key == *key)
            .and_then(Forward::local)
    }

    /// Where a forward already connecting for `key` came from, so a click can
    /// join it instead of starting a second SSH child.
    pub(crate) fn starting(&self, key: &Key) -> Option<Origin> {
        self.forwards
            .iter()
            .find(|forward| {
                forward.key == *key && matches!(forward.state, State::Starting) && forward.is_live()
            })
            .map(|forward| forward.origin)
    }

    /// Whether a listed tunnel is open. Dead children are pruned on the next
    /// scan.
    pub(crate) fn is_open_listed(&self, key: &Key) -> bool {
        self.listed_entry(key).is_some_and(Forward::is_open_listed)
    }

    /// Whether a listed tunnel is still connecting for `key`.
    pub(crate) fn is_opening_listed(&self, key: &Key) -> bool {
        self.listed_entry(key)
            .is_some_and(Forward::is_opening_listed)
    }

    /// Cancels a listed port's activity while keeping its remembered local
    /// port. Dropping the child kills SSH.
    pub(crate) fn close_listed(&mut self, key: &Key) -> bool {
        let Some(index) = self.listed_index(key) else {
            return false;
        };
        let forward = &mut self.forwards[index];
        if !forward.is_live() {
            return false;
        }
        forward.attempt = None;
        forward.handle = None;
        #[cfg(test)]
        {
            forward.scripted = None;
        }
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
                continue;
            }
            if matches!(forward.state, State::Listening { .. }) && !forward.alive() {
                forward.handle = None;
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

    /// Drops every listed attempt and tunnel without waiting for children,
    /// keeping hand-started forwards.
    pub(crate) fn close_all_listed(&mut self) {
        self.forwards
            .retain(|forward| forward.origin == Origin::Manual);
    }

    fn listed_open_count(&self) -> usize {
        self.forwards
            .iter()
            .filter(|forward| forward.is_open_listed())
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
        self.forwards.retain(|forward| keep(&forward.key.target));
        self.forwards.len() != before
    }

    /// Kills every child at once, without waiting for any.
    pub fn stop_all(&mut self) {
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
            attempt: None,
            scripted: None,
        });
    }

    /// Begins a listed attempt whose worker result is scripted, for tests.
    #[cfg(test)]
    pub(crate) fn start_scripted(&mut self, key: &Key, result: Option<u16>) -> Result<Option<u16>> {
        let remote_port = NonZeroU16::new(key.port).ok_or(Error::Port)?;
        let preferred = self.begin_listed_with(key, remote_port, |_| Ok(None))?;
        if let Some(index) = self.listed_index(key) {
            self.forwards[index].scripted = Some(result);
        }
        Ok(preferred)
    }

    /// A listed tunnel around an existing child, standing in for an open
    /// tunnel in tests.
    #[cfg(all(test, unix))]
    pub(crate) fn insert_listed(&mut self, key: Key, child: std::process::Child, local: u16) {
        let handle = PortForward::fixture(Some(child), std::iter::empty());
        self.forwards.retain(|forward| forward.key != key);
        self.forwards.push(Forward {
            key,
            origin: Origin::Listed,
            state: State::Listening { local_port: local },
            remembered: None,
            handle: Some(handle),
            attempt: None,
            scripted: None,
        });
    }

    /// A listed tunnel whose connecting child is `child`, for cancellation
    /// tests.
    #[cfg(all(test, unix))]
    pub(crate) fn insert_listed_attempt(&mut self, key: Key, child: std::process::Child) {
        let attempt = PortForward::fixture(Some(child), std::iter::empty());
        self.forwards.retain(|forward| forward.key != key);
        self.forwards.push(Forward {
            key,
            origin: Origin::Listed,
            state: State::Starting,
            remembered: None,
            handle: None,
            attempt: Some(attempt),
            scripted: None,
        });
    }

    #[cfg(all(test, unix))]
    pub(crate) fn listed_len(&self) -> usize {
        self.listed_open_count()
    }

    /// A listed tunnel reported open, for tests with an existing child.
    #[cfg(all(test, unix))]
    pub(crate) fn finish_listed_handle(
        &mut self,
        key: &Key,
        child: std::process::Child,
        local: u16,
    ) {
        let handle = PortForward::fixture(Some(child), std::iter::empty());
        self.forwards.retain(|forward| forward.key != *key);
        self.forwards.push(Forward {
            key: key.clone(),
            origin: Origin::Listed,
            state: State::Listening { local_port: local },
            remembered: Some(local),
            handle: Some(handle),
            attempt: None,
            scripted: None,
        });
    }

    /// Takes the children's reports, oldest first.
    pub fn poll(&mut self) -> Vec<Report> {
        let mut reports = Vec::new();
        for index in 0..self.forwards.len() {
            match self.forwards[index].origin {
                Origin::Manual => {
                    while let Some(event) = self.forwards[index]
                        .handle
                        .as_ref()
                        .and_then(PortForward::try_event)
                    {
                        let notice = self.forwards[index].apply(event);
                        reports.push(Report::Notice(notice));
                    }
                }
                Origin::Listed => {
                    self.poll_listed(index, &mut reports);
                }
            }
        }
        self.prune_listed_idle();
        reports
    }

    fn poll_listed(&mut self, index: usize, reports: &mut Vec<Report>) {
        #[cfg(test)]
        if let Some(scripted) = self.forwards[index].scripted.take() {
            let key = self.forwards[index].key.clone();
            match scripted {
                Some(local_port) => {
                    let forward = &mut self.forwards[index];
                    forward.attempt = None;
                    forward.handle = None;
                    forward.state = State::Listening { local_port };
                    forward.remembered = Some(local_port);
                    self.remember_exclusively(&key, local_port);
                    reports.push(Report::ListedListening { key, local_port });
                }
                None => {
                    let forward = &mut self.forwards[index];
                    forward.attempt = None;
                    if forward.handle.is_none() {
                        forward.state = listed_ended();
                    }
                    reports.push(Report::ListedFailed {
                        key,
                        error: spaceport_client::Error::ForwardTimeout,
                    });
                }
            }
        }
        while let Some(event) = self.forwards[index]
            .attempt
            .as_ref()
            .and_then(PortForward::try_event)
        {
            match self.forwards[index].apply_listed_attempt(event) {
                ListedUpdate::Listening { local_port } => {
                    let key = self.forwards[index].key.clone();
                    self.remember_exclusively(&key, local_port);
                    reports.push(Report::ListedListening { key, local_port });
                }
                ListedUpdate::Failed(error) => {
                    let key = self.forwards[index].key.clone();
                    reports.push(Report::ListedFailed { key, error });
                }
            }
        }
        while let Some(event) = self.forwards[index]
            .handle
            .as_ref()
            .and_then(PortForward::try_event)
        {
            self.forwards[index].apply_listed_open(event);
        }
    }

    fn remember_exclusively(&mut self, key: &Key, local_port: u16) {
        for other in &mut self.forwards {
            if other.origin == Origin::Listed
                && other.key != *key
                && other.remembered == Some(local_port)
            {
                other.remembered = None;
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
