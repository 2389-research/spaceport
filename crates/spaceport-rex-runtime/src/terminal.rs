// ABOUTME: Own who may open a Rex terminal stream and under which device generation.
// ABOUTME: Refuse a stale generation, a wrong role or block, and a cancelled ticket before dialling.
//!
//! A terminal attachment is requested under one connection generation and opens
//! its stream only while the device still holds that generation. A write carries
//! no generation of its own: it goes to the live stream the attachment's guard
//! owns, and a late input result cannot act.

use std::sync::Arc;

/// One pane's place on one device: the session and block the server names it
/// by. A key is unique within one device only, so it is always handed over
/// with the generation that names that device.
pub type SessionKey = (Arc<str>, Arc<str>);

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod error;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub use error::Error;

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests;

#[cfg(any(target_os = "macos", target_os = "linux"))]
use {
    crate::{epoch::Epoch, session::Session},
    spaceport_backend::{Role, TerminalId},
    spaceport_rex_client::{
        control::{Pin, Terminal},
        device::connect_pending,
        ssh,
    },
    std::sync::{OnceLock, Weak},
};

/// One pane's attachment to a device's connection: the generation it was
/// requested under, the pane it may open, the address and identity it dials,
/// and the stream guard the open terminal keeps. Dropping the attachment drops
/// the guard, which revokes every write the terminal could still make.
///
/// Opening is the only way a stream is made, and it refuses a generation the
/// device has left before anything is dialled: a late input or resize asks the
/// attachment, never a stream of its own.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub struct Attachment {
    /// The generation the device held when this attachment was requested.
    epoch: Epoch,
    /// The session and block this attachment may open.
    key: SessionKey,
    /// The window the block must still sit in when the attachment opens.
    window: Arc<str>,
    /// The saved target address this attachment dials.
    target: String,
    /// The identity the device verified, demanded of the server it dials.
    pin: Arc<Pin>,
    /// The ticket the caller holds while this attachment may open a stream.
    cancel: Weak<()>,
    /// The streams this attachment opened, alive as long as the attachment is.
    guard: OnceLock<ssh::Guard>,
    /// The data channel's own handle, cloned for the native fixture's cut test.
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    socket: Arc<OnceLock<std::os::unix::net::UnixStream>>,
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
impl Attachment {
    /// One pane's attachment for the device connection `epoch` names: the
    /// address to dial, the identity its server must answer with, the session
    /// and block to join, the window the block must still sit in, and the
    /// ticket the caller holds while the attachment may open a stream.
    pub fn new(
        target: String,
        pin: Arc<Pin>,
        key: SessionKey,
        window: Arc<str>,
        epoch: Epoch,
        cancel: Weak<()>,
    ) -> Self {
        Self {
            epoch,
            key,
            window,
            target,
            pin,
            cancel,
            guard: OnceLock::new(),
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket: Arc::new(OnceLock::new()),
        }
    }

    /// Records the fixture's own handle on the data channel, so the native test
    /// can cut the stream this attachment opens.
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    pub fn with_socket(mut self, socket: Arc<OnceLock<std::os::unix::net::UnixStream>>) -> Self {
        self.socket = socket;
        self
    }

    /// Opens the terminal stream for `id` on `role`, under the generation this
    /// attachment was requested with. The generation is checked first and
    /// nothing is dialled when the device has left it; then the role and block
    /// are checked as the identity refusal they always were, and a dead ticket
    /// writes nothing.
    ///
    /// The worker keeps both channels alive through `session.detach` by holding
    /// the attachment, whose guard owns them.
    pub fn open(&self, session: &Session, id: &TerminalId, role: Role) -> Result<Terminal, Error> {
        if session.epoch() != Some(&self.epoch) {
            return Err(Error::Stale {
                expected: self.epoch.clone(),
                current: session.epoch().cloned(),
            });
        }
        if role != Role::Active || id.as_str() != self.key.1.as_ref() {
            return Err(spaceport_rex_client::Error::Identity.into());
        }
        let pair = connect_pending(&self.target, self.cancel.clone())?;
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        if let spaceport_rex_client::device::Channel::Unix(stream) = &pair.screens {
            let _ = self.socket.set(
                stream
                    .try_clone()
                    .map_err(spaceport_rex_client::Error::from)?,
            );
        }
        let (terminal, guard) =
            pair.attach(&self.pin, &self.key.0, id.as_str(), self.cancel.clone())?;
        // The block can move after the last roster tick. Verify its current placement.
        terminal.check_window(&self.window)?;
        // The worker keeps both channels alive through session.detach.
        self.guard
            .set(guard)
            .map_err(|_| spaceport_rex_client::Error::Disconnected)?;
        Ok(terminal)
    }
}
