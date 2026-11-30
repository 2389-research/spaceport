//! Forwarding one of a saved device's listening ports from its menu: the port
//! someone typed, and the address SSH answers it on. The forwards themselves —
//! one `ssh -N -L` child each, its live state and the reports it sends — stay
//! the window's.

use std::num::NonZeroU16;

/// The remote port `text` names, or `None` when it names none: the digits of a
/// port from 1 to 65535, as the page's field holds them. A port that is not one
/// is refused by the page the field is on, which stays open and says why.
pub fn port(text: &str) -> Option<NonZeroU16> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// The host and port a forward listening on `local_port` answers at, as its row
/// shows it. `127.0.0.1`, not `localhost`: SSH listens on IPv4 loopback only,
/// and a browser trying `::1` first would reach whatever else listens there.
pub fn local(local_port: u16) -> String {
    format!("127.0.0.1:{local_port}")
}

/// The page a forward listening on `local_port` opens, at [`local`]'s address.
pub fn address(local_port: u16) -> String {
    format!("http://{}/", local(local_port))
}
