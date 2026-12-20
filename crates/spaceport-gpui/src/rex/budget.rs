// ABOUTME: Re-export the fleet's shared stream pools from the runtime.
// ABOUTME: Keep the window's call sites on `rex::budget` unchanged.
//!
//! The fleet's stream pools and the rule that picks a device to charge live in
//! `spaceport_rex_runtime::budget`, and the tests that pin them run there. This
//! module only re-exports the rules the window uses, so its call sites stay
//! where they are.

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use spaceport_rex_runtime::budget::{
    INPUT_WORKERS, PARKED_PER_DEVICE, PARKED_STREAMS, SCREEN_STALL_TICKS, evict,
};
