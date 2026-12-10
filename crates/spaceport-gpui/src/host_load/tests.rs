// ABOUTME: Tests the host load sampler's parsers, its change detection, and
// ABOUTME: what a host's row says and colours.
#![allow(clippy::expect_used, clippy::unwrap_used)]

#[cfg(any(target_os = "linux", target_os = "macos"))]
use super::sample::COMMAND;
use super::{
    Error, HostLoad, Load, Memory, MemoryPressure, Reading,
    sample::{Cpu, Sample, parse},
};
use spaceport_remote::Host;

mod change_detection;
mod linux_sources;
mod macos_sources;
mod respawn;
mod row;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod this_machine;
mod unavailable;

/// A load a healthy machine reports, for tests that only care that one exists.
fn load(cpu: f32, memory: Memory) -> Load {
    Load {
        cpu: Some(cpu),
        memory,
    }
}
