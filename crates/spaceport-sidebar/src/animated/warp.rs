//! The 2389 warp set: a plasma ring turning round its core while the agent
//! works, a hazard prism pulsing when it needs you, a star locked in its orbit
//! when done, a dormant cryo-ring at rest, and a burst of static when nothing
//! is known. The ring and the prism are the only two that move, as working
//! always does and a drawn blocked mark may.

use super::{asset, moving, pulse};
use gpui::prelude::*;
use gpui::{AnyElement, Transformation, percentage};
use spaceport_client::protocol::AgentStatus;

/// The ring turns slowly enough to read as an orbit; the prism pulses quickly
/// enough to read as a warning, and both are whole at the loop's first frame.
pub(super) const TURN_MS: u64 = 1100;
pub(super) const PULSE_MS: u64 = 820;

pub(super) fn mark(status: AgentStatus, size: f32, color: u32) -> AnyElement {
    let mark = |selector: &'static str, name: &'static str| asset(selector, name, size, color);
    match status {
        AgentStatus::Working => moving(
            mark("status-warp", "icons/status-warp-working.svg"),
            "status-warp",
            TURN_MS,
            |delta| Transformation::rotate(percentage(delta)),
        )
        .into_any_element(),
        AgentStatus::Blocked => moving(
            mark("status-warp-prism", "icons/status-warp-blocked.svg"),
            "status-warp-prism",
            PULSE_MS,
            pulse,
        )
        .into_any_element(),
        AgentStatus::Done => {
            mark("status-warp-star", "icons/status-warp-done.svg").into_any_element()
        }
        AgentStatus::Idle => {
            mark("status-warp-cryo", "icons/status-warp-idle.svg").into_any_element()
        }
        AgentStatus::Unknown => {
            mark("status-warp-static", "icons/status-warp-unknown.svg").into_any_element()
        }
    }
}
