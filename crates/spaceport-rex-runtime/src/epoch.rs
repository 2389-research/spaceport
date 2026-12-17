// ABOUTME: Pair every Rex event with the device and connection generation it came from.
// ABOUTME: Mint one generation per attempted connection, so a late result cannot land.
//!
//! A device that is opened again is a different connection to the same address,
//! and a result from the one before it must not change what the window holds
//! (RX04). [`Epoch::begin`] is the only way to make a generation, so the window
//! can compare an epoch and never invent one.

use crate::device::DeviceKey;
use std::sync::atomic::{AtomicU64, Ordering};

/// The generation of one connection. Each connection this app run begins takes
/// the next number, so a generation is never reused while the run lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Generation(u64);

/// The next generation this process will mint. Relaxed ordering is enough: a
/// generation is only ever compared with the value its own connection carried,
/// never read as a clock or published on its own.
static NEXT: AtomicU64 = AtomicU64::new(1);

impl Generation {
    fn next() -> Self {
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// One device and the generation of the connection that produced an event.
/// Every roster, receipt and channel result carries one, and a device compares
/// an arriving one with the epoch it holds now.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Epoch {
    device: DeviceKey,
    generation: Generation,
}

impl Epoch {
    /// Begin one attempted connection to `device`: the runtime mints its
    /// generation, and the connection's streams stamp what they deliver with
    /// it until the device is opened again.
    pub fn begin(device: DeviceKey) -> Self {
        Self {
            device,
            generation: Generation::next(),
        }
    }

    /// Whether `arriving` came from this connection. A device asks this of the
    /// epoch it holds now: a result stamped with anything else is dropped
    /// before it reaches a cell, a selection or an operation record.
    pub fn carries(&self, arriving: &Self) -> bool {
        self == arriving
    }
}

#[cfg(test)]
mod tests;
