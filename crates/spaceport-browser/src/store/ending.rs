// ABOUTME: Keeps explicit tab endings on their originating Core across outages.
// ABOUTME: Each attempt owns one acknowledgment mailbox in the app-wide store.
use super::{Location, Scope, Store, Tab, TabId, TerminalId, valid_core_id};
use serde::{Deserialize, Serialize};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    time::{Duration, Instant},
};

pub(super) const MAX_IN_FLIGHT: usize = 4;
const MAX_BACKOFF: Duration = Duration::from_secs(30);

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct LegacyOwner {
    pub(super) tab: TabId,
    pub(super) terminal: TerminalId,
    core: String,
}

impl LegacyOwner {
    pub(super) fn valid(&self, tabs: &[Tab]) -> bool {
        let mut matching = tabs.iter().filter(|tab| tab.id == self.tab);
        valid_core_id(&self.core)
            // A Herdr 1 pane ID is the whole ID. Only a Core address names a
            // machine, and a group keeps that owner itself.
            && !self.terminal.as_str().contains('/')
            && matching.next().is_some_and(|tab| {
                matches!(tab.scope, Scope::Legacy(_)) && drives(tab, &self.terminal)
            })
            && matching.next().is_none()
    }
}

fn drives(tab: &Tab, terminal: &TerminalId) -> bool {
    matches!(&tab.location, Some(Location::CoreTerminal { panes, observe: false, .. }) if panes.contains(terminal))
}

/// A Core terminal address as Core spells it: the machine's name when the
/// address names one, and the local ID. `t7` here and `box` with `t7` of
/// `box/t7` on a machine this Core added. At most one slash, both sides
/// present; None for every other shape.
fn address_parts(address: &str) -> Option<(Option<&str>, &str)> {
    match address.split_once('/') {
        None => Some((None, address)),
        Some((machine, local)) if !machine.is_empty() && !local.is_empty() => {
            (!local.contains('/')).then_some((Some(machine), local))
        }
        Some(_) => None,
    }
}

/// The machine a group's scope names, in the spelling Core puts in front of
/// that machine's terminal addresses. `None` for a group on this Core.
pub(super) fn group_machine(tab: &Tab) -> Option<&str> {
    match &tab.scope {
        Scope::Core(scope) => scope.machine_id.as_deref(),
        Scope::Legacy(_) => None,
    }
}

/// One pane of `tab` under the address the Core that shows the group reports
/// for it. A machine-scoped group holds that machine's own terminals, which
/// Core lists under the machine's name: its `t7` is `box/t7` here. A pane
/// already spelled with another machine is not this group's terminal.
fn reported_address(tab: &Tab, terminal: &TerminalId) -> Option<TerminalId> {
    let (named, local) = address_parts(terminal.as_str())?;
    let Some(machine) = group_machine(tab) else {
        return Some(terminal.clone());
    };
    if named.is_some_and(|named| named != machine) {
        return None;
    }
    // A machine's name cannot hold the slash an address separates on.
    if machine.contains('/') {
        return None;
    }
    TerminalId::new(format!("{machine}/{local}")).ok()
}

/// The pane of `tab` its Core reports as `address`: the pane itself, or a
/// machine-scoped group's own terminal under the address that names it.
/// `None` for a mirror, a pane of an earlier tree and another Core's address.
fn driven_at<'a>(tab: &'a Tab, address: &TerminalId) -> Option<&'a TerminalId> {
    let Some(Location::CoreTerminal {
        panes,
        observe: false,
        ..
    }) = &tab.location
    else {
        return None;
    };
    panes
        .terminals()
        .into_iter()
        .find(|pane| reported_address(tab, pane).as_ref() == Some(address))
}

// A deliberately narrow candidate filter, not a parser for every Core
// selector, on a local ID or the machine-qualified address that holds one.
// The worker must still verify the actual address on this Core.
fn candidate_address(terminal: &TerminalId) -> bool {
    address_parts(terminal.as_str())
        .map(|(_, local)| local)
        .is_some_and(|local| {
            local.strip_prefix('t').is_some_and(|n| {
                !n.starts_with('0')
                    && n.bytes().all(|b| b.is_ascii_digit())
                    && n.parse::<u64>().is_ok()
            })
        })
}

const PENDING: u8 = 0;
const DISPATCHED: u8 = 1;
const CANCELLED: u8 = 2;

/// One lookup's authority. Dropping the handle without a final outcome lets
/// the store retry a transient failure, including failure to start a worker.
pub struct EndingAttempt {
    permission: Arc<AtomicU8>,
    done: SyncSender<Completion>,
}

enum Completion {
    Confirmed,
    Revoked,
}

impl EndingAttempt {
    /// Commit to sending immediately after the lookup. A concurrent reopen
    /// can cancel the lookup, but cannot recall a request already dispatched.
    pub fn dispatch(&self) -> bool {
        self.permission
            .compare_exchange(PENDING, DISPATCHED, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    pub fn confirm(self) {
        let _ = self.done.try_send(Completion::Confirmed);
    }

    pub fn revoke(self) {
        let _ = self.done.try_send(Completion::Revoked);
    }
}

pub(super) struct Ending {
    core: String,
    terminal: TerminalId,
    delay: Duration,
    state: State,
}

enum State {
    Pending,
    Retry(Instant),
    InFlight {
        done: Receiver<Completion>,
        permission: Arc<AtomicU8>,
        next: Next,
    },
}

enum Next {
    RetryOnFailure,
    Withdraw,
    FreshClose,
}

impl Ending {
    fn ready(&self, core: &str, now: Instant) -> bool {
        self.core == core
            && match self.state {
                State::Pending => true,
                State::Retry(at) => now >= at,
                State::InFlight { .. } => false,
            }
    }
}

fn owner<'a>(owners: &'a [LegacyOwner], tab: &'a Tab, terminal: &TerminalId) -> Option<&'a str> {
    if !drives(tab, terminal) {
        return None;
    }
    match &tab.scope {
        // The Core that shows the group lists every terminal it holds, a
        // machine's own under its machine-qualified address.
        Scope::Core(scope)
            if tab.scope.valid_workspace(&tab.workspace_id)
                && reported_address(tab, terminal).is_some() =>
        {
            Some(&scope.hub_core_id)
        }
        Scope::Core(_) => None,
        Scope::Legacy(_) => owners
            .iter()
            .find(|owner| owner.tab == tab.id && owner.terminal == *terminal)
            .map(|owner| owner.core.as_str()),
    }
}

// Opening, moving, editing or detaching a driver revokes any lookup that
// has not committed to send. Keep counting the worker until it exits.
pub(super) fn withdraw(endings: &mut Vec<Ending>, owners: &[LegacyOwner], tab: &Tab) {
    endings.retain_mut(|ending| {
        let Some(pane) = driven_at(tab, &ending.terminal) else {
            return true;
        };
        if owner(owners, tab, pane).is_some_and(|core| core != ending.core) {
            return true;
        }
        let State::InFlight {
            permission, next, ..
        } = &mut ending.state
        else {
            return false;
        };
        let _ =
            permission.compare_exchange(PENDING, CANCELLED, Ordering::AcqRel, Ordering::Acquire);
        *next = Next::Withdraw;
        true
    });
}

/// The ownership `proof` records for `tab`, when it names a Core that ran it.
pub(super) fn proven(tab: &Tab, proof: Option<(&TerminalId, &str)>) -> Option<LegacyOwner> {
    let (terminal, core) = proof?;
    let owner = LegacyOwner {
        tab: tab.id,
        terminal: terminal.clone(),
        core: core.to_owned(),
    };
    owner.valid(std::slice::from_ref(tab)).then_some(owner)
}

// Record proof before checking cancellations: a known driver on A must
// never appear ownerless and cancel a same-address lookup on B.
pub(super) fn inserted(
    endings: &mut Vec<Ending>,
    owners: &mut Vec<LegacyOwner>,
    tab: &Tab,
    proof: Option<(&TerminalId, &str)>,
) {
    owners.extend(proven(tab, proof));
    withdraw(endings, owners, tab);
}

impl Store {
    pub fn terminal_core(&self, tab: TabId, terminal: &TerminalId) -> Option<&str> {
        owner(&self.legacy_owners, self.get(tab)?, terminal)
    }

    /// The Core whose end closing `tab` sends for one of its panes, and the
    /// address it sends: a machine-scoped group's own terminal under the
    /// machine's name, which is how Core lists it. `None` when no Core is
    /// proven to have run the pane, or its address cannot be spelled.
    pub fn terminal_end(&self, tab: TabId, terminal: &TerminalId) -> Option<(&str, TerminalId)> {
        let tab = self.get(tab)?;
        Some((
            owner(&self.legacy_owners, tab, terminal)?,
            reported_address(tab, terminal)?,
        ))
    }

    /// Records `core` as the Core that ran `terminal` in `tab`, as opening it
    /// from a spawn does, so a test can prove a pane it never spawned.
    #[cfg(feature = "test-support")]
    pub fn prove_terminal_for_test(&mut self, tab: TabId, terminal: &TerminalId, core: &str) {
        let Some(index) = self.tab_index(tab) else {
            return;
        };
        inserted(
            &mut self.ending,
            &mut self.legacy_owners,
            &self.tabs[index],
            Some((terminal, core)),
        );
    }

    // An unproven driver could still be on this Core. Never assume it is elsewhere.
    // `closing` is the tab on its way out, which must not count as another
    // window's driver; a claim runs after that tab has left the store.
    fn shared(&self, core: &str, address: &TerminalId, closing: Option<TabId>) -> bool {
        self.tabs
            .iter()
            .filter(|tab| Some(tab.id) != closing)
            .any(|tab| {
                driven_at(tab, address).is_some_and(|pane| {
                    owner(&self.legacy_owners, tab, pane).is_none_or(|other| other == core)
                })
            })
    }

    /// Whether closing `tab` queues `terminal`'s end, as `queue_endings` does:
    /// the store ends that address, knows the Core that ran it, and no other
    /// driving tab shows the same terminal.
    pub fn will_queue_end(&self, tab: &Tab, terminal: &TerminalId) -> bool {
        self.queued_end_core(tab, terminal).is_some()
    }

    /// The Core whose end closing `tab` queues for `terminal`, and the address
    /// it queues, if any.
    fn queued_end_core<'a>(
        &'a self,
        tab: &'a Tab,
        terminal: &TerminalId,
    ) -> Option<(&'a str, TerminalId)> {
        let address = reported_address(tab, terminal)?;
        if !candidate_address(&address) {
            return None;
        }
        let core = owner(&self.legacy_owners, tab, terminal)?;
        (!self.shared(core, &address, Some(tab.id))).then_some((core, address))
    }

    pub(super) fn queue_endings(&mut self, tab: &Tab) {
        let Some(Location::CoreTerminal {
            panes,
            observe: false,
            ..
        }) = &tab.location
        else {
            return;
        };
        for terminal in panes.terminals() {
            let Some((core, address)) = self
                .queued_end_core(tab, terminal)
                .map(|(core, address)| (core.to_owned(), address))
            else {
                continue;
            };
            if let Some(ending) = self
                .ending
                .iter_mut()
                .find(|e| e.core == core && e.terminal == address)
            {
                if let State::InFlight { next, .. } = &mut ending.state
                    && matches!(next, Next::Withdraw)
                {
                    *next = Next::FreshClose;
                }
                continue;
            }
            self.ending.push(Ending {
                core,
                terminal: address,
                delay: Duration::from_secs(1),
                state: State::Pending,
            });
        }
    }

    pub fn has_ending(&self) -> bool {
        !self.ending.is_empty()
    }

    pub fn endings_in_flight(&self) -> usize {
        self.ending
            .iter()
            .filter(|e| matches!(e.state, State::InFlight { .. }))
            .count()
    }

    pub fn ending_ready(&self, core: &str, now: Instant) -> bool {
        self.ending.iter().any(|e| e.ready(core, now))
    }

    /// Return the number revoked without confirmation. An old attempt can
    /// never confirm, retry or suppress a later explicit close.
    pub fn poll_endings(&mut self, now: Instant) -> usize {
        let mut revoked = 0;
        self.ending.retain_mut(|ending| {
            let State::InFlight { done, next, .. } = &ending.state else {
                return true;
            };
            let outcome = done.try_recv();
            if matches!(outcome, Err(TryRecvError::Empty)) {
                return true;
            }
            if matches!(outcome, Ok(Completion::Revoked)) {
                revoked += 1;
            }
            match next {
                Next::Withdraw => return false,
                Next::FreshClose => {
                    ending.state = State::Pending;
                    ending.delay = Duration::from_secs(1);
                }
                Next::RetryOnFailure if outcome.is_ok() => return false,
                Next::RetryOnFailure => {
                    ending.state = State::Retry(now + ending.delay);
                    ending.delay = (ending.delay * 2).min(MAX_BACKOFF);
                }
            }
            true
        });
        revoked
    }

    /// Claims one attempt across all windows. A driver opened during the
    /// outage supersedes the old close; its own close can enqueue a new one.
    pub fn claim_ending(
        &mut self,
        core: &str,
        now: Instant,
    ) -> Option<(TerminalId, EndingAttempt)> {
        if self.endings_in_flight() >= MAX_IN_FLIGHT {
            return None;
        }
        while let Some(index) = self.ending.iter().position(|e| e.ready(core, now)) {
            if self.shared(core, &self.ending[index].terminal, None) {
                self.ending.remove(index);
                continue;
            }
            let (ack, done) = mpsc::sync_channel(1);
            let permission = Arc::new(AtomicU8::new(PENDING));
            self.ending[index].state = State::InFlight {
                done,
                permission: permission.clone(),
                next: Next::RetryOnFailure,
            };
            return Some((
                self.ending[index].terminal.clone(),
                EndingAttempt {
                    done: ack,
                    permission,
                },
            ));
        }
        None
    }
}
