//! Why a frame did not reach the stage, so the box can fall back to the plain
//! document instead of showing a stage that cannot draw.
//!
//! A frame is drawn from embedded constants and has no host to fail against, so
//! the failures here are a picture that did not come back at the box it was
//! drawn for and a scene that panicked while drawing it. Both end the same way:
//! the box keeps its words, its keys and its reading position, shows the
//! credits alone, and does not ask the renderer again until it opens anew.

use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub(in crate::about) enum Error {
    /// A scene panicked while drawing the frame; the worker turns the unwind
    /// into this rather than letting it run through the executor.
    #[error("a scene panicked while drawing a frame")]
    Panicked,
    /// The picture that came back is not the box it was drawn for: a size that
    /// does not multiply out, or a surface the resample could not fill.
    #[error("the picture is not the box the stage asked for")]
    Picture,
}
