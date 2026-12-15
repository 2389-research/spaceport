//! The 2389 saucer set: a saucer wobbling over its tractor beam while the
//! agent works, an urgent beacon pulsing when it needs you, the saucer docked
//! under a star when done, a dim silhouette hovering at rest, and a crop circle
//! when nothing is known. The saucer rocks rather than turns, so the set reads
//! apart from the two whose working mark is a ring.

use super::{asset, moving, pulse};
use gpui::prelude::*;
use gpui::{AnyElement, Transformation, radians};
use spaceport_client::protocol::AgentStatus;

/// How far the saucer rocks either side of level, in degrees: enough to read as
/// hovering, too little to tilt the beam out of its slot.
pub(super) const ROCK_DEGREES: f32 = 7.;
/// A wobble slow enough to read as hovering, and a beacon that pulses fastest
/// of the three sets because an alien wants you now.
pub(super) const WOBBLE_MS: u64 = 1600;
pub(super) const BEACON_MS: u64 = 620;

pub(super) fn mark(status: AgentStatus, size: f32, color: u32) -> AnyElement {
    let mark = |selector: &'static str, name: &'static str| asset(selector, name, size, color);
    match status {
        AgentStatus::Working => moving(
            mark("status-saucer", "icons/status-saucer-working.svg"),
            "status-saucer",
            WOBBLE_MS,
            |delta| Transformation::rotate(radians(rock(delta).to_radians())),
        )
        .into_any_element(),
        AgentStatus::Blocked => moving(
            mark("status-saucer-beacon", "icons/status-saucer-blocked.svg"),
            "status-saucer-beacon",
            BEACON_MS,
            pulse,
        )
        .into_any_element(),
        AgentStatus::Done => {
            mark("status-saucer-docked", "icons/status-saucer-done.svg").into_any_element()
        }
        AgentStatus::Idle => {
            mark("status-saucer-hover", "icons/status-saucer-idle.svg").into_any_element()
        }
        AgentStatus::Unknown => {
            mark("status-saucer-crop", "icons/status-saucer-unknown.svg").into_any_element()
        }
    }
}

/// The saucer's tilt in degrees `delta` of the way through its wobble: level at
/// the start, so the frame GPUI holds under reduced motion sits upright, then
/// as far as [`ROCK_DEGREES`] either side.
pub(super) fn rock(delta: f32) -> f32 {
    (delta * std::f32::consts::TAU).sin() * ROCK_DEGREES
}
