// ABOUTME: Exposes a native Herdr session to Swift through UniFFI.
// ABOUTME: Keeps protocol decoding and action targeting inside Rust.
mod controller;
pub(crate) use controller::history;
mod idle;
mod liveness;
mod projection;
mod reconnect;
mod roster;
mod ssh;

pub use controller::{
    MobileError, MobileSession,
    pane_tools::{MobilePaneAction, MobilePaneActions},
};
pub use history::{HistoryCursor, HistoryMatch, HistorySearch};
pub use idle::{IdleAgeGroup, IdleSample, idle_age_group, use_saved_idle};
pub use projection::{
    HostChallenge, InputTarget, MobileAgentObservation, MobileCell, MobileCoverage, MobileImage,
    MobileImageFormat, MobileImagePlacement, MobileImageScene, MobilePane, MobilePaneMap,
    MobilePaneRect, MobileReading, MobileScroll, MobileTab, MobileTerminal, MobileView,
    MobileWorkspace,
};
pub use roster::{MobileRoster, MobileRosterRequest};
pub use ssh::*;
uniffi::setup_scaffolding!();

#[cfg(test)]
use {
    controller::geometry,
    projection::{OwnedNavigationTarget, Projection},
};
#[cfg(test)]
mod tests;
