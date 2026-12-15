//! The 2389 radar set: a phosphor sweep turning round a blip while the agent
//! works, a reticle pulsing on its target when it needs you, a locked check
//! when done, a standby ring at rest, and a lost scanline when nothing is
//! known. Working and blocked move, as they do in every 2389 set.

use super::{asset, moving, pulse};
use gpui::prelude::*;
use gpui::{AnyElement, Transformation, percentage};
use spaceport_client::protocol::AgentStatus;

/// A sweep a little slower than the warp ring, so the three sets do not read
/// as one animation, and a reticle that snaps rather than drifts.
pub(super) const SWEEP_MS: u64 = 1400;
pub(super) const PULSE_MS: u64 = 760;

pub(super) fn mark(status: AgentStatus, size: f32, color: u32) -> AnyElement {
    let mark = |selector: &'static str, name: &'static str| asset(selector, name, size, color);
    match status {
        AgentStatus::Working => moving(
            mark("status-radar", "icons/status-radar-working.svg"),
            "status-radar",
            SWEEP_MS,
            |delta| Transformation::rotate(percentage(delta)),
        )
        .into_any_element(),
        AgentStatus::Blocked => moving(
            mark("status-radar-lock", "icons/status-radar-blocked.svg"),
            "status-radar-lock",
            PULSE_MS,
            pulse,
        )
        .into_any_element(),
        AgentStatus::Done => {
            mark("status-radar-check", "icons/status-radar-done.svg").into_any_element()
        }
        AgentStatus::Idle => {
            mark("status-radar-standby", "icons/status-radar-idle.svg").into_any_element()
        }
        AgentStatus::Unknown => {
            mark("status-radar-lost", "icons/status-radar-unknown.svg").into_any_element()
        }
    }
}
