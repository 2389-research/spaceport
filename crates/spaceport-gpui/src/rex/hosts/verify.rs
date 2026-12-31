// ABOUTME: Read one Rex address once to learn the identity it answers with.
// ABOUTME: Check a changed address here before any saved record is replaced.
use super::Error;
use spaceport_rex_client::device::{Connection, connect_pending};
use std::sync::Weak;

/// Run on the background executor. The identity `address` answered with: one
/// passive control request, closed again without observing a session or opening
/// a shell.
///
/// The pin is what the address claimed, not what is saved: `Host::new` binds it
/// to the address and the caller compares its server and account with the saved
/// record, so nothing is trusted on the strength of the old one. `ticket` is
/// the request that asked for the read: a caller that gave up drops it, and
/// the read stops instead of holding two `ssh` children open for nothing.
pub(super) fn address(address: &str, ticket: Weak<()>) -> Result<Vec<u8>, Error> {
    let Connection {
        guard,
        observer,
        pin,
        screens,
    } = connect_pending(address, ticket)?;
    // A check never activates: the streams close with this call, so the read
    // leaves no connection behind and no roster is taken.
    drop((guard, observer, screens));
    Ok(pin)
}
