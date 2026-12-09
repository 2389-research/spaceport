//! Why reading a host's system load failed.

use spaceport_remote::host_shell;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    #[error("Could not read system load on this host.")]
    Scan(#[source] host_shell::Error),
    #[error("This host reported no system load that can be read.")]
    Unreadable,
    #[error("System load cannot be read on this platform.")]
    Unsupported,
    // keep-sorted end
}
