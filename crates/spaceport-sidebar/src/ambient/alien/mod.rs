//! The alien instruments: ten invented information displays, ported from the
//! handoff's `core.js` and `instruments.js` as pure geometry. Each frame is an
//! ordered list of quads, strokes and fills a study draws in the room the
//! sidebar's rows leave it, and nothing here reads the clock or the theme.
//!
//! [`layout`] picks that room and [`commands`] fills it. The studies' own
//! figures are ported one file at a time into `plots`, which is the table
//! [`commands`] dispatches through; the helpers they draw with are [`G`]'s.

mod engine;
mod math;
mod plots;
mod preamble;

pub use engine::{Command, G, Ink, QUIET_ROOM, Stage, StageKind, Sweep, commands, layout, phase};
pub use math::{TAU, arc_points, clamp, fract, hash, polar, pulse, ramp, sample};

#[cfg(test)]
mod tests;
