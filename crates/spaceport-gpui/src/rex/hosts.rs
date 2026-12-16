// ABOUTME: Store desktop Rex targets separately from the Herdr device catalog.
// ABOUTME: Check the current Rex server and account against the saved identity on every connection.
use serde::{Deserialize, Serialize};
use spaceport_remote::setup::device_label;
use spaceport_rex_client::{Object, control::Pin, device::Target, ssh};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
};

const FILE: &str = "rex-hosts.json";
const MAX_HOSTS: usize = 64;
const MAX_BYTES: u64 = 256 * 1024;
const MAX_ID_BYTES: usize = 256;

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("This Rex target or label already belongs to another saved device")]
    Conflict,
    #[error("The Rex host or account changed")]
    Identity,
    #[error("Invalid Rex device details")]
    Invalid,
    #[error("Could not access saved Rex devices")]
    Io(#[from] io::Error),
    #[error("Could not read the saved Rex device format")]
    Json(#[from] serde_json::Error),
    #[error("Invalid Rex device label")]
    Label(#[from] spaceport_remote::setup::Error),
    #[error("The Rex device list is full")]
    Limit,
    #[error("Could not verify the Rex identity")]
    Probe(#[from] spaceport_rex_client::Error),
    #[error("Could not read or save Rex devices")]
    State(#[from] spaceport_state_file::Error),
    #[error("Rex needs a private Spaceport state file")]
    UnsafePath,
}

/// A server restart changes the instance ID. Each connection supplies
/// its own instance pin to the control client, never one from the last run.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Host {
    account: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    gid: Option<u32>,
    host_id: String,
    pub(crate) label: String,
    pub(crate) target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    uid: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_id: Option<String>,
}

impl Host {
    pub(crate) fn new(target: &str, label: &str, pin: &[u8]) -> Result<Self, Error> {
        let pin = Pin::decode(pin)?;
        let matches = match Target::parse(target).ok_or(Error::Invalid)? {
            Target::Ssh(_) => pin
                .principal
                .uid
                .is_some_and(|uid| pin.endpoint == ssh::endpoint(uid)),
            Target::Local(_) => pin.principal.uid.is_some(),
            Target::Tailscale(_) => pin.endpoint == target,
        };
        if !matches {
            return Err(Error::Identity);
        }
        let host = Self {
            account: pin.account,
            gid: pin.principal.gid,
            host_id: pin.host_id,
            label: device_label(label, target)?,
            target: target.to_owned(),
            uid: pin.principal.uid,
            user_id: pin.principal.user_id,
        };
        host.validate()?;
        Ok(host)
    }

    pub(crate) fn verify(&self, pin: &[u8]) -> Result<(), Error> {
        if Self::new(&self.target, &self.label, pin)? != *self {
            return Err(Error::Identity);
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), Error> {
        let valid_peer = match Target::parse(&self.target).ok_or(Error::Invalid)? {
            Target::Ssh(_) | Target::Local(_) => {
                self.uid.is_some() && self.gid.is_some() && self.user_id.is_none()
            }
            Target::Tailscale(_) => {
                self.uid.is_none()
                    && self.gid.is_none()
                    && self.user_id.as_ref().is_some_and(|id| {
                        !id.trim().is_empty()
                            && id.len() <= MAX_ID_BYTES
                            && !id.chars().any(spaceport_client::text::unsafe_char)
                    })
            }
        };
        if !valid_peer
            || self.label != device_label(&self.label, &self.target)?
            || self.label.chars().any(spaceport_client::text::unsafe_char)
            || [&self.account, &self.host_id].into_iter().any(|field| {
                field.is_empty()
                    || field.len() > MAX_ID_BYTES
                    || field.trim() != field
                    || field.chars().any(spaceport_client::text::unsafe_char)
            })
        {
            return Err(Error::Invalid);
        }
        Ok(())
    }

    fn conflicts(&self, other: &Self) -> bool {
        self.target == other.target || self.label == other.label
    }
}

fn directory() -> Result<PathBuf, Error> {
    crate::preferences::state_dir()
        .filter(|dir| dir.is_absolute())
        .ok_or(Error::UnsafePath)
}

/// Run on the background executor. A missing catalog starts empty.
pub(crate) fn load() -> Result<Vec<Host>, Error> {
    load_from(&directory()?)
}

/// Run on the background executor after verifying the connection.
pub(crate) fn save(host: &Host) -> Result<(), Error> {
    save_in(&directory()?, host)
}

fn check_directory(dir: &Path) -> Result<bool, Error> {
    let meta = match fs::symlink_metadata(dir) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        result => result?,
    };
    if !meta.is_dir() || meta.uid() != nix::unistd::geteuid().as_raw() || meta.mode() & 0o022 != 0 {
        return Err(Error::UnsafePath);
    }
    Ok(true)
}

fn load_from(dir: &Path) -> Result<Vec<Host>, Error> {
    if !check_directory(dir)? {
        return Ok(Vec::new());
    }
    read_hosts(dir)
}

fn read_hosts(dir: &Path) -> Result<Vec<Host>, Error> {
    let path = dir.join(FILE);
    let meta = match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        result => result?,
    };
    if !meta.is_file() || meta.uid() != nix::unistd::geteuid().as_raw() || meta.mode() & 0o077 != 0
    {
        return Err(Error::UnsafePath);
    }
    let bytes = spaceport_state_file::read(&path, MAX_BYTES)?.ok_or(Error::UnsafePath)?;
    let records: Vec<Object<Host>> = serde_json::from_slice(&bytes)?;
    if records.len() > MAX_HOSTS {
        return Err(Error::Limit);
    }
    let mut hosts = Vec::with_capacity(records.len());
    for Object(host) in records {
        host.validate()?;
        if hosts.iter().any(|saved| host.conflicts(saved)) {
            return Err(Error::Conflict);
        }
        hosts.push(host);
    }
    Ok(hosts)
}

fn save_in(dir: &Path, host: &Host) -> Result<(), Error> {
    host.validate()?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    if !check_directory(dir)? {
        return Err(Error::UnsafePath);
    }
    // The catalog inode changes on every atomic replace. Lock its stable
    // directory across the read and write so parallel adds keep both records.
    let lock = fs::File::open(dir)?;
    lock.lock()?;
    let mut hosts = read_hosts(dir)?;
    if hosts.contains(host) {
        return Ok(());
    }
    if hosts.iter().any(|saved| saved.conflicts(host)) {
        return Err(Error::Conflict);
    }
    if hosts.len() >= MAX_HOSTS {
        return Err(Error::Limit);
    }
    hosts.push(host.clone());
    spaceport_state_file::write(&dir.join(FILE), &hosts)?;
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "2026-12-14: invalid fixture data and child panics must fail the test"
)]
mod tests;
