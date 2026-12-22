// ABOUTME: Choose a Rex connection from the saved address without probing other transports.
// ABOUTME: Bind the observer and screen connections to the same authenticated server.
use crate::{Error, Result, control::Control, local, ssh};
#[cfg(test)]
use std::time::Duration;
use std::{path::Path, sync::Weak, time::Instant};
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod attach;
mod channel;
mod opening;
pub use channel::Channel;
pub(crate) use opening::Opening;
#[cfg(test)]
mod tests;

/// Normalize new form input once. A previously saved SSH alias named
/// "local" retains its original meaning when loaded from the catalog.
pub fn address(input: &str) -> String {
    if input == "local" {
        "local://".to_owned()
    } else if input.starts_with("https://") {
        input
            .strip_suffix('/')
            .unwrap_or(input)
            .to_ascii_lowercase()
    } else {
        input.to_owned()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target<'a> {
    Local(Option<&'a Path>),
    Ssh(&'a str),
    Tailscale(&'a str),
}

impl<'a> Target<'a> {
    pub fn parse(target: &'a str) -> Option<Self> {
        if target == "local://" {
            Some(Self::Local(None))
        } else if let Some(path) = target.strip_prefix("unix://") {
            let path = Path::new(path);
            (path.is_absolute()
                && path.file_name().is_some()
                && !path
                    .components()
                    .any(|part| part == std::path::Component::ParentDir)
                && !target.chars().any(char::is_control)
                && target.len() <= 1024)
                .then_some(Self::Local(Some(path)))
        } else if let Some(host) = crate::tailnet_host(target) {
            Some(Self::Tailscale(host))
        } else {
            ssh::valid_target(target).then_some(Self::Ssh(target))
        }
    }
}

pub struct Connection {
    pub guard: ssh::Guard,
    pub observer: Channel,
    pub pin: Vec<u8>,
    pub screens: Channel,
}

fn discover(
    stream: Channel,
    address: &str,
    pending: Weak<()>,
    deadline: Instant,
) -> Result<crate::control::Pin> {
    // Pings can keep a read alive indefinitely, even before the identity reply.
    let _guard = ssh::Guard::own(stream.stop_handle()?, pending, deadline)?;
    Control::open_at(stream, address)?.identify(address)
}

pub fn connect_pending(address: &str, pending: Weak<()>) -> Result<Connection> {
    let opening = Opening::new(pending.clone());
    let deadline = opening.deadline;
    let target = Target::parse(address).ok_or(Error::Untrusted)?;
    // An SSH alias reaches Rex through its own forward, not a channel here.
    if let Target::Ssh(host) = target {
        let pair = ssh::connect_pending(host, pending)?;
        return Ok(Connection {
            guard: pair.guard,
            observer: pair.observer.into(),
            pin: pair.pin,
            screens: pair.screens.into(),
        });
    }
    let default = match target {
        Target::Local(None) => Some(opening.lookup(local::default_path)?),
        _ => None,
    };
    let path = match target {
        Target::Local(Some(path)) => Some(path),
        Target::Local(None) => default.as_deref(),
        _ => None,
    };
    let open = || open_channel(target, path, &opening, Channel::tls);
    // Only server identity is available until the caller checks its saved record.
    let pin = discover(open()?, address, pending.clone(), deadline)?;
    if let Some(path) = path {
        local::verify(&pin, path)?;
    }
    let observer = open()?;
    let screens = open()?;
    let guard = ssh::Guard::own(
        [observer.stop_handle()?, screens.stop_handle()?],
        pending,
        deadline,
    )?;
    Ok(Connection {
        guard,
        observer,
        screens,
        pin: serde_json::to_vec(&pin)?,
    })
}

/// The channel one connection over `target` opens: a local socket for a local
/// address, and the direct TLS stream for a tailnet HTTPS host. An SSH alias
/// never arrives here, and no other channel exists for any target, so a
/// host-only endpoint cannot reach a local socket or an SSH forward. `tls` is
/// the one TLS constructor, so a test can read which channel a target builds
/// without a socket.
fn open_channel(
    target: Target<'_>,
    path: Option<&Path>,
    opening: &Opening,
    tls: impl FnOnce(&str, &Opening) -> Result<Channel>,
) -> Result<Channel> {
    match target {
        Target::Local(local) => {
            let path = local.or(path).ok_or(Error::Untrusted)?;
            Ok(local::connect_pending(path, opening)?.into())
        }
        Target::Tailscale(host) => tls(host, opening),
        Target::Ssh(_) => Err(Error::Untrusted),
    }
}

/// Restore passive exports only on the observer's exact endpoint and instance.
/// Keep the guard until the replacement sampler stops.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn reopen_screens(
    address: &str,
    expected: &crate::control::Pin,
    pending: Weak<()>,
) -> Result<(crate::control::Screens, ssh::Guard)> {
    let opening = Opening::new(pending.clone());
    opening.check()?;
    let (channel, guard) = match Target::parse(address).ok_or(Error::Untrusted)? {
        Target::Ssh(host) => {
            let (stream, guard) = ssh::screen(host, expected, pending)?;
            (Channel::Unix(stream), guard)
        }
        target => {
            let channel = match target {
                Target::Local(path) => {
                    let default;
                    let path = if let Some(path) = path {
                        path
                    } else {
                        default = opening.lookup(local::default_path)?;
                        &default
                    };
                    local::verify(expected, path)?;
                    Channel::Unix(local::connect_pending(path, &opening)?)
                }
                Target::Tailscale(host) if expected.endpoint == address => {
                    Channel::tls(host, &opening)?
                }
                _ => return Err(Error::Identity),
            };
            let guard = ssh::Guard::own(channel.stop_handle()?, pending, opening.deadline)?;
            (channel, guard)
        }
    };
    let screens = crate::control::Screens::open(channel, &serde_json::to_vec(expected)?)?;
    guard.activate()?;
    Ok((screens, guard))
}
