// ABOUTME: Keeps explicit tab endings on their originating Core across outages.
// ABOUTME: Each attempt owns one acknowledgment mailbox in the app-wide store.
use super::{Location, Scope, Store, Tab, TabId, TerminalId, valid_core_id};
use serde::{Deserialize, Serialize};
use std::{
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError},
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

pub(super) struct Ending {
    core: String,
    terminal: TerminalId,
    delay: Duration,
    state: State,
}

enum State {
    Pending,
    Retry(Instant),
    InFlight { done: Receiver<()>, retry: bool },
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

impl Store {
    /// A spawn receipt or a move from a known owner is proof for this pane
    /// alone. A restored legacy workspace or a connected window is not.
    pub fn record_terminal_core(&mut self, tab: TabId, terminal: &TerminalId, core: &str) {
        let owner = LegacyOwner {
            tab,
            terminal: terminal.clone(),
            core: core.to_owned(),
        };
        if owner.valid(&self.tabs) && self.terminal_core(tab, terminal).is_none() {
            self.legacy_owners.push(owner);
            self.save();
        }
    }

    pub fn terminal_core(&self, tab: TabId, terminal: &TerminalId) -> Option<&str> {
        self.owner(self.get(tab)?, terminal)
    }

    fn owner<'a>(&'a self, tab: &'a Tab, terminal: &TerminalId) -> Option<&'a str> {
        if !drives(tab, terminal) || terminal.as_str().contains('/') {
            return None;
        }
        match &tab.scope {
            Scope::Core(scope)
                if scope.machine_id.is_none() && tab.scope.valid_workspace(&tab.workspace_id) =>
            {
                Some(&scope.hub_core_id)
            }
            Scope::Core(_) => None,
            Scope::Legacy(_) => self
                .legacy_owners
                .iter()
                .find(|owner| owner.tab == tab.id && owner.terminal == *terminal)
                .map(|owner| owner.core.as_str()),
        }
    }

    // An unproven driver could still be on this Core. Never assume it is elsewhere.
    fn shared(&self, core: &str, terminal: &TerminalId) -> bool {
        self.tabs.iter().any(|tab| {
            drives(tab, terminal) && self.owner(tab, terminal).is_none_or(|other| other == core)
        })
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
            let Some(core) = self.owner(tab, terminal).map(str::to_owned) else {
                continue;
            };
            if self.shared(&core, terminal) {
                continue;
            }
            if let Some(ending) = self
                .ending
                .iter_mut()
                .find(|e| e.core == core && e.terminal == *terminal)
            {
                if let State::InFlight { retry, .. } = &mut ending.state {
                    *retry = true;
                }
                continue;
            }
            self.ending.push(Ending {
                core,
                terminal: terminal.clone(),
                delay: Duration::from_secs(1),
                state: State::Pending,
            });
        }
    }

    // A tab reopened and then detached before the next tick still protects
    // its terminals. Count an already-running worker until it answers.
    pub(super) fn withdraw_endings(&mut self, tab: &Tab) {
        let Some(Location::CoreTerminal {
            panes,
            observe: false,
            ..
        }) = &tab.location
        else {
            return;
        };
        for terminal in panes.terminals() {
            let core = self.owner(tab, terminal).map(str::to_owned);
            self.ending.retain_mut(|ending| {
                if ending.terminal != *terminal
                    || core.as_ref().is_some_and(|id| id != &ending.core)
                {
                    return true;
                }
                if let State::InFlight { retry, .. } = &mut ending.state {
                    *retry = false;
                    return true;
                }
                false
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

    /// Only a positive acknowledgment retires an attempt. A failed launch,
    /// request or worker drops its sender, making the close retryable.
    pub fn poll_endings(&mut self, now: Instant) {
        self.ending.retain_mut(|ending| {
            let State::InFlight { done, retry } = &ending.state else {
                return true;
            };
            match done.try_recv() {
                Ok(()) => return false,
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) if !retry => return false,
                Err(TryRecvError::Disconnected) => {
                    ending.state = State::Retry(now + ending.delay);
                    ending.delay = (ending.delay * 2).min(MAX_BACKOFF);
                }
            }
            true
        });
    }

    /// Claims one attempt across all windows. A driver opened during the
    /// outage supersedes the old close; its own close can enqueue a new one.
    pub fn claim_ending(
        &mut self,
        core: &str,
        now: Instant,
    ) -> Option<(TerminalId, SyncSender<()>)> {
        if self.endings_in_flight() >= MAX_IN_FLIGHT {
            return None;
        }
        while let Some(index) = self.ending.iter().position(|e| e.ready(core, now)) {
            if self.shared(core, &self.ending[index].terminal) {
                self.ending.remove(index);
                continue;
            }
            let (ack, done) = mpsc::sync_channel(1);
            self.ending[index].state = State::InFlight { done, retry: true };
            return Some((self.ending[index].terminal.clone(), ack));
        }
        None
    }
}
