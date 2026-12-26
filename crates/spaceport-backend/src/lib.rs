#![doc = include_str!("../README.md")]

mod error;
pub mod program;
pub mod resume;
pub mod revision;
mod terminal;
mod wheel;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;

use std::time::Duration;

pub use error::{Error, Result};
pub use spaceport_protocol::{
    AgentStatus, ClientKeyCode, ClientKeyKind, ClientMouseButton, ClientMouseGeometry,
    ClientMouseKind, ClientMousePosition, ClientPaneInputEvent, CursorState, FrameData,
    PaneSurfacePatchRow, PaneSurfaceScrollMetrics,
};
pub use terminal::{
    Change, Exit, Foreground, KeyReporting, MAX_CELLS, MAX_SIDE, MAX_TERMINAL_ID, Refusal, Role,
    RunState, Size, Spawn, SurfaceUpdate, TerminalId, TerminalInfo,
};
pub use wheel::{WheelGrid, WheelHit};

/// What attaches one host's terminals.
///
/// Moved to the worker thread that attaches, so implementations are
/// `Send + Sync`. `attach` may block on the host: never call it on the UI
/// thread.
pub trait Backend: Send + Sync {
    type Error: std::error::Error + Send + Sync + 'static;
    type Terminal: Terminal<Error = Self::Error>;

    /// Shows `id` at `size`. An observer never types into or resizes it.
    fn attach(
        &self,
        id: &TerminalId,
        size: Size,
        role: Role,
    ) -> Result<Self::Terminal, Self::Error>;
}

/// One attached terminal, owned by the worker that drains it.
pub trait Terminal: Send {
    type Error: std::error::Error + Send + Sync + 'static;

    /// Keys, text, pastes, and mouse reports, encoded for the program's
    /// current modes by whichever side emulates the terminal.
    fn input(&mut self, input: &ClientPaneInputEvent) -> Result<(), Self::Error>;

    /// Return false only if no input was applied. Poll output and check cancellation before another attempt.
    fn try_input(&mut self, input: &ClientPaneInputEvent) -> Result<bool, Self::Error> {
        self.input(input).map(|()| true)
    }

    fn resize(&mut self, size: Size) -> Result<(), Self::Error>;

    /// Why `resize` failed while the attachment stayed alive, when the
    /// backend can tell that from transport loss. Answer only for a reply
    /// the host sent: any other error ends the worker as before.
    fn resize_refused(&self, _error: &Self::Error) -> Option<Refusal> {
        None
    }

    fn focus(&mut self, focused: bool) -> Result<(), Self::Error>;

    /// Local history for the last frame. Only backends with a local
    /// emulator expose a draggable scrollbar.
    fn scroll_metrics(&mut self) -> Option<PaneSurfaceScrollMetrics> {
        None
    }

    /// Move within local history without sending input to the program. An
    /// offset past the history this backend holds lands on its oldest row, so
    /// a caller that needs to know compares it with `scroll_metrics` first.
    fn scroll_to(&mut self, _offset_from_bottom: u64) {}

    /// What changed, waiting at most `timeout`; empty when nothing did.
    fn next(&mut self, timeout: Duration) -> Result<Vec<SurfaceUpdate>, Self::Error>;
}
