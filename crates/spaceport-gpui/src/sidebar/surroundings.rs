//! What the ambient scenes hear of the world about the agents: how hard the
//! machines are working, and how each agent came to the state its row shows.
//!
//! Both are what the sidebar already shows in words. The load is the one the host
//! rows print, so turning that off leaves the scenes calm, and an agent's history
//! is the one its age is counted from.

use crate::{SpaceportWindow, state::LiveState};
use spaceport_client::protocol::ClientShellAgent;
use spaceport_sidebar::ambient;
use std::time::{Duration, Instant};

/// How long a scene takes to follow a new reading. Readings are seconds apart,
/// and a scene that took each at once would jump.
const FOLLOW: Duration = Duration::from_millis(2_500);

impl SpaceportWindow {
    /// How hard the busiest watched machine is working, from 0 to 1. A machine
    /// nothing was read from counts for nothing.
    pub(super) fn ambient_load(&self) -> f32 {
        self.watched_hosts()
            .iter()
            .filter_map(|host| self.host_load.get(host))
            .map(crate::host_load::Load::strain)
            .fold(0., f32::max)
    }
}

/// How `agent` came to its state, as this window saw it, at `now_ms`.
///
/// A change made while the connection was down was not seen to happen, and one
/// that only renewed the state is no change, so neither names a state before it.
pub(super) fn turn(
    live: &LiveState,
    agent: &ClientShellAgent,
    now_ms: u64,
) -> Option<ambient::Turn> {
    let change = live.idle_tracker.change(&agent.pane_id)?;
    // An idle spell remembered from an earlier launch is older than this run.
    let since = live
        .agent_idle(&agent.pane_id)
        .filter(|_| change.idle_restored)
        .map_or(change.observed_ms, |idle| idle.first_observed_ms);
    let from = change
        .previous
        .filter(|last| !last.across_gap && last.status != agent.agent_status)
        .map(|last| last.status);
    // Slow Animations slows what follows a change as it does the loop.
    let second = crate::motion::duration(Duration::from_secs(1)).as_secs_f32();
    let age = Duration::from_millis(now_ms.checked_sub(since)?).as_secs_f32() / second;
    Some(ambient::Turn { from, age })
}

/// A level that follows its readings smoothly.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Swell {
    from: f32,
    to: f32,
    /// When the latest reading came, or `None` before the first, which is shown at
    /// once.
    since: Option<Instant>,
}

impl Swell {
    /// The level at `now`, on its way to `reading`.
    pub(super) fn toward(&mut self, reading: f32, now: Instant) -> f32 {
        let Some(since) = self.since else {
            *self = Self {
                from: reading,
                to: reading,
                since: Some(now),
            };
            return reading;
        };
        let shown = crate::motion::progress(since, now, FOLLOW)
            .map_or(self.to, |k| self.from + (self.to - self.from) * k);
        if reading != self.to {
            *self = Self {
                from: shown,
                to: reading,
                since: Some(now),
            };
        }
        shown
    }
}

#[cfg(test)]
mod tests;
