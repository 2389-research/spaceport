// ABOUTME: Connect to an existing local Rex socket from a blocking worker.
// ABOUTME: Verify the listener before connecting and the kernel peer before sending data.
use crate::{Error, Result, control::Pin, device::Opening};
use nix::sys::socket::{getsockopt, sockopt};
use nix::unistd::{Gid, Uid};
use socket2::SockAddr;
use std::{
    fs,
    os::unix::{
        fs::{FileTypeExt, MetadataExt},
        net::UnixStream,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
    time::Duration,
};

#[cfg(test)]
mod tests;

pub fn default_path() -> Result<PathBuf> {
    #[cfg(target_os = "macos")]
    let path = std::env::home_dir()
        .ok_or(Error::Untrusted)?
        .join("Library/Application Support/rex/server.sock");
    #[cfg(target_os = "linux")]
    let path = PathBuf::from(format!("/run/user/{}/rex/server.sock", Uid::effective()));
    Ok(path)
}

/// Call on a worker. A connect alone can start a socket-activated service.
/// Require a running Rex owner first, then authenticate the accepted peer.
pub fn connect(path: &Path) -> Result<UnixStream> {
    let owner = Arc::new(());
    connect_pending(path, &Opening::new(Arc::downgrade(&owner)))
}

pub(crate) fn connect_pending(path: &Path, opening: &Opening) -> Result<UnixStream> {
    let owned = path.to_owned();
    opening.lookup(move || verify_path(&owned))?;
    let pid = listener(path, opening)?;
    let socket = opening.dial(&SockAddr::unix(path)?)?;
    let stream = UnixStream::from(std::os::fd::OwnedFd::from(socket));
    if !peer_matches(&stream, pid) {
        return Err(Error::Untrusted);
    }
    let timeout = Some(Duration::from_secs(4));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    Ok(stream)
}

fn verify_path(path: &Path) -> Result<()> {
    let uid = Uid::effective();
    let parent = path.parent().ok_or(Error::Untrusted)?;
    if !path.is_absolute() || path.canonicalize()?.as_os_str() != path.as_os_str() {
        return Err(Error::Untrusted);
    }
    let dir = fs::symlink_metadata(parent)?;
    let meta = fs::symlink_metadata(path)?;
    if !dir.is_dir()
        || dir.uid() != uid.as_raw()
        || dir.mode() & 0o022 != 0
        || !meta.file_type().is_socket()
        || meta.uid() != uid.as_raw()
        || meta.mode() & 0o077 != 0
    {
        return Err(Error::Untrusted);
    }
    Ok(())
}

fn inspect(command: &mut Command, opening: &Opening) -> Result<Vec<u8>> {
    opening.check()?;
    let mut child = command
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    opening.inspect(&mut child)
}

pub fn verify(pin: &Pin, path: &Path) -> Result<()> {
    if !path.is_absolute()
        || pin.principal.kind != "peer"
        || pin.principal.transport != "unix"
        || pin.principal.uid != Some(Uid::effective().as_raw())
        || pin.principal.gid != Some(Gid::effective().as_raw())
        || !matches_path(&pin.endpoint, path)
    {
        return Err(Error::Identity);
    }
    Ok(())
}

// Rex URL-escapes paths, including the space in Application Support.
fn matches_path(endpoint: &str, path: &Path) -> bool {
    let Some(encoded) = endpoint.strip_prefix("unix://") else {
        return false;
    };
    let mut bytes = encoded.bytes();
    for &expected in path.as_os_str().as_encoded_bytes() {
        let byte = match bytes.next() {
            Some(b'%') => {
                let mut digit = || bytes.next().and_then(|b| char::from(b).to_digit(16));
                let (Some(a), Some(b)) = (digit(), digit()) else {
                    return false;
                };
                (a * 16 + b) as u8
            }
            Some(b) => b,
            None => return false,
        };
        if byte != expected {
            return false;
        }
    }
    bytes.next().is_none()
}

#[cfg(target_os = "macos")]
fn listener(path: &Path, opening: &Opening) -> Result<i32> {
    let out = inspect(
        spaceport_client::new_command("/usr/sbin/lsof")
            .args(["-nP", "-Fpcu", "-a", "-U", "--"])
            .arg(path),
        opening,
    )?;
    let owner = std::str::from_utf8(&out).map_err(|_| Error::Untrusted)?;
    mac_listener(owner).ok_or(Error::Untrusted)
}

#[cfg(target_os = "macos")]
fn mac_listener(owner: &str) -> Option<i32> {
    let mut lines = owner.lines();
    let pid = lines.next()?.strip_prefix('p')?.parse::<i32>().ok()?;
    if pid <= 1
        || lines.next()? != "crex"
        || lines.next()?.strip_prefix('u')?.parse::<u32>().ok()? != Uid::effective().as_raw()
    {
        return None;
    }
    let mut descriptors = lines.peekable();
    descriptors.peek()?;
    descriptors
        .all(|line| {
            line.strip_prefix('f')
                .is_some_and(|fd| fd.parse::<u32>().is_ok())
        })
        .then_some(pid)
}

#[cfg(target_os = "macos")]
fn peer_matches(stream: &UnixStream, pid: i32) -> bool {
    nix::unistd::getpeereid(stream)
        .is_ok_and(|(uid, gid)| uid == Uid::effective() && gid == Gid::effective())
        && getsockopt(stream, sockopt::LocalPeerPid) == Ok(pid)
}

#[cfg(target_os = "linux")]
fn listener(path: &Path, opening: &Opening) -> Result<i32> {
    let path = path.to_str().ok_or(Error::Untrusted)?;
    let out = inspect(
        spaceport_client::new_command("/usr/bin/ss").arg("-lxnpH"),
        opening,
    )?;
    let pid = linux_listener(&out, path).ok_or(Error::Untrusted)?;
    if fs::read_link(format!("/proc/{pid}/exe"))?.file_name() != Some(std::ffi::OsStr::new("rex")) {
        return Err(Error::Untrusted);
    }
    Ok(pid)
}

#[cfg(any(target_os = "linux", test))]
fn linux_listener(rows: &[u8], path: &str) -> Option<i32> {
    // Socket names can contain spaces. Unrelated names need not be UTF-8.
    let mut matches = rows.split(|b| *b == b'\n').filter_map(|line| {
        let mut rest = line.trim_ascii_start();
        for _ in 0..4 {
            let end = rest.iter().position(u8::is_ascii_whitespace)?;
            rest = rest[end..].trim_ascii_start();
        }
        let suffix = rest.strip_prefix(path.as_bytes())?;
        suffix
            .first()?
            .is_ascii_whitespace()
            .then_some((line, suffix))
    });
    let (line, suffix) = matches.next()?;
    let mut fields = std::str::from_utf8(line).ok()?.split_ascii_whitespace();
    if matches.next().is_some() || fields.next()? != "u_str" || fields.next()? != "LISTEN" {
        return None;
    }
    let mut row = std::str::from_utf8(suffix).ok()?.split_ascii_whitespace();
    let owner = row
        .nth(3)?
        .strip_prefix("users:((\"rex\",pid=")?
        .strip_suffix("))")?;
    let (pid, fd) = owner.split_once(",fd=")?;
    fd.parse::<u32>().ok()?;
    let pid = pid.parse::<i32>().ok()?;
    (pid > 1 && row.next().is_none()).then_some(pid)
}

#[cfg(target_os = "linux")]
fn peer_matches(stream: &UnixStream, pid: i32) -> bool {
    getsockopt(stream, sockopt::PeerCredentials).is_ok_and(|peer| {
        peer.pid() == pid
            && peer.uid() == Uid::effective().as_raw()
            && peer.gid() == Gid::effective().as_raw()
    })
}
