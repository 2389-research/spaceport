// ABOUTME: Store desktop Rex targets separately from the Herdr device catalog.
// ABOUTME: Check the current Rex server and account against the saved identity on every connection.
// ABOUTME: Edit one saved device at a time under the catalog's own lock, and only write what validated.
use serde::{Deserialize, Serialize};
use spaceport_remote::setup::device_label;
use spaceport_rex_client::{Object, control::Pin, device, device::Target, ssh};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
    sync::{Arc, Weak},
};

mod verify;

const FILE: &str = "rex-hosts.json";
const MAX_HOSTS: usize = 64;
const MAX_BYTES: u64 = 256 * 1024;
const MAX_ID_BYTES: usize = 256;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("More than one saved Rex device answers to that name; use its address")]
    Ambiguous,
    #[error("This Rex target or label already belongs to another saved device")]
    Conflict,
    #[error(
        "The device moved again since the question was asked; answer it at its current address"
    )]
    Decision,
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
    #[error("That saved Rex device is gone")]
    Missing,
    #[error("Could not verify the Rex identity")]
    Probe(#[from] spaceport_rex_client::Error),
    #[error("Could not read or save Rex devices")]
    State(#[from] spaceport_state_file::Error),
    #[error(
        "That device's next Connect has to be confirmed in the app before it connects by itself"
    )]
    Unconfirmed,
    #[error("Rex needs a private Spaceport state file")]
    UnsafePath,
}

/// A server restart changes the instance ID. Each connection supplies
/// its own instance pin to the control client, never one from the last run.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Host {
    account: String,
    /// Whether Spaceport opens this device by itself after a restart. A record
    /// saved before this preference existed reads as off, so no saved device
    /// starts connecting because of an upgrade.
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) automatic: bool,
    /// Which readdress this record's question is about: every move writes a
    /// fresh id, and the answer the panel sends has to name the one it was
    /// shown. A newer move makes the shown one stale, so an older answer
    /// refuses instead of clearing the question the record holds now (#1469).
    /// A record saved before this existed has none, and an answer without one
    /// confirms it, as it always did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) decision: Option<String>,
    /// Whether a launch, a retry or a restart may open this saved device. A
    /// disabled device stays in the list and every one of those leaves it
    /// closed, and its automatic connection is paused rather than turned off.
    /// A record saved before this existed reads as enabled, so an upgrade
    /// disables nothing.
    #[serde(default = "enabled_by_default", skip_serializing_if = "is_true")]
    pub(crate) enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    gid: Option<u32>,
    host_id: String,
    pub(crate) label: String,
    pub(crate) target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    uid: Option<u32>,
    /// Whether the next Connect still has to be answered by a person before
    /// anything is dialled. A changed address is a new trust decision, so it
    /// turns this on and only that answer turns it off. A record saved before
    /// this existed reads as confirmed, so no upgrade starts asking.
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) unconfirmed: bool,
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
            automatic: false,
            decision: None,
            enabled: true,
            gid: pin.principal.gid,
            host_id: pin.host_id,
            label: device_label(label, target)?,
            target: target.to_owned(),
            uid: pin.principal.uid,
            unconfirmed: false,
            user_id: pin.principal.user_id,
        };
        host.validate()?;
        Ok(host)
    }

    /// The account the address was verified against, which a rename never
    /// changes: the label is a name and this is what the record is about.
    pub(crate) fn account(&self) -> &str {
        &self.account
    }

    pub(crate) fn gid(&self) -> Option<u32> {
        self.gid
    }

    /// The server's own ID, from the verification the device was saved from.
    pub(crate) fn host_id(&self) -> &str {
        &self.host_id
    }

    pub(crate) fn uid(&self) -> Option<u32> {
        self.uid
    }

    pub(crate) fn user_id(&self) -> Option<&str> {
        self.user_id.as_deref()
    }

    /// Whether the automatic connection this record holds is in force now. A
    /// disabled device keeps the preference it was given and pauses it until
    /// it is switched back on.
    pub(crate) fn automatic_active(&self) -> bool {
        self.enabled && self.automatic
    }

    /// Whether this record's address has moved. A readdress writes the
    /// decision its question is about, and confirming only answers the
    /// question, so a record that still carries one is a moved device.
    pub(crate) fn moved(&self) -> bool {
        self.decision.is_some()
    }

    pub(crate) fn verify(&self, pin: &[u8]) -> Result<(), Error> {
        let observed = Self::new(&self.target, &self.label, pin)?;
        if !self.same_device(&observed) {
            return Err(Error::Identity);
        }
        Ok(())
    }

    /// The label, launch and enable settings, pending confirmation and the
    /// move it is about belong to the client. All other fields bind the
    /// server.
    pub(crate) fn same_device(&self, other: &Self) -> bool {
        let mut observed = other.clone();
        observed.automatic = self.automatic;
        observed.decision.clone_from(&self.decision);
        observed.enabled = self.enabled;
        observed.label.clone_from(&self.label);
        observed.unconfirmed = self.unconfirmed;
        self == &observed
    }

    /// Whether `other` is this device reached another way: the same Rex server
    /// under the same account. A changed address may change how the device is
    /// reached and nothing else, so this is what the new one has to answer.
    fn answers_like(&self, other: &Self) -> bool {
        self.account == other.account && self.host_id == other.host_id
    }

    /// The record a new address verified as, keeping the name the device is
    /// saved under. The identity is the one the new address answered, never the
    /// one the old address was saved with. The automatic connection saved for
    /// the old address does not transfer: the new address proves it is the same
    /// server, not that the person wanted this one opened by itself, so the
    /// launch stops opening it and the next Connect asks first.
    fn readdressed(&self, addressed: Host) -> Result<Self, Error> {
        if !addressed.answers_like(self) {
            return Err(Error::Identity);
        }
        let readdressed = Self {
            automatic: false,
            decision: Some(uuid::Uuid::new_v4().to_string()),
            // A device switched off stays off: moving its address is not a
            // reason to start opening it again.
            enabled: self.enabled,
            label: self.label.clone(),
            unconfirmed: true,
            ..addressed
        };
        readdressed.validate()?;
        Ok(readdressed)
    }

    /// The same device under another name. The label is a label: the target and
    /// the verified identity it was saved from stay as they are.
    fn renamed(&self, typed: &str) -> Result<Self, Error> {
        let renamed = Self {
            label: label(typed, &self.target)?,
            ..self.clone()
        };
        renamed.validate()?;
        Ok(renamed)
    }

    /// Whether `other` is the same saved row: the target names the device and
    /// the label names the row, so either one already taken is a conflict.
    fn conflicts(&self, other: &Self) -> bool {
        self.target == other.target || self.label == other.label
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
}

fn enabled_by_default() -> bool {
    true
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn is_true(value: &bool) -> bool {
    *value
}

/// The saved name a typed label becomes, or why it cannot be one: the same
/// rules the record validates. A rename runs this before it writes, so a name
/// the catalog would refuse is caught while the user is still in the panel.
pub(crate) fn label(typed: &str, target: &str) -> Result<String, Error> {
    let label = device_label(typed, target)?;
    if label.chars().any(spaceport_client::text::unsafe_char) {
        return Err(Error::Invalid);
    }
    Ok(label)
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

/// The saved address `typed` becomes: written the one way every Rex address is
/// written, and refused when it is not one a device can be reached at. The Add
/// Device form and a changed address run this same rule, so no panel accepts
/// what the form would refuse.
pub(crate) fn address(typed: &str) -> Result<String, Error> {
    let address = device::address(typed.trim());
    if Target::parse(&address).is_none() {
        return Err(Error::Invalid);
    }
    Ok(address)
}

/// Run on the background executor, before anything is written. The saved device
/// `target` under the address `typed`: the same Rex server under the same
/// account, read once from the new address itself. A different server is a
/// different device, so this refuses rather than carrying the old identity over
/// to a new one. `update` saves what this answers; a check that fails leaves the
/// saved record alone.
pub(crate) fn readdress(target: &str, typed: &str) -> Result<Host, Error> {
    readdress_at(&directory()?, target, typed)
}

fn readdress_at(dir: &Path, target: &str, typed: &str) -> Result<Host, Error> {
    let saved = resolve_in(&load_from(dir)?, target)?;
    let address = address(typed)?;
    // A readdress has no parked request behind it, so it keeps its own ticket
    // alive: the dial stops only with this call.
    let ticket = Arc::new(());
    let addressed = Host::new(
        &address,
        &saved.label,
        &verify::address(&address, Arc::downgrade(&ticket))?,
    )?;
    if !addressed.answers_like(&saved) {
        return Err(Error::Identity);
    }
    Ok(addressed)
}

/// Run on the background executor, before anything is written. An SSH alias a
/// local caller proposed, verified over both SSH channels and bound to the
/// server ID and account the caller expected. The alias must be an SSH
/// target, and a different identity is refused; nothing is saved or
/// installed here, because the person answers in the app's own Add Device
/// dialog.
pub(crate) fn proposed(
    alias: &str,
    label: &str,
    expected_host_id: &str,
    expected_account: &str,
    ticket: Weak<()>,
) -> Result<Host, Error> {
    let target = address(alias)?;
    if !matches!(Target::parse(&target), Some(Target::Ssh(_))) {
        return Err(Error::Invalid);
    }
    let pin = verify::address(&target, ticket)?;
    proposed_pin(&target, label, expected_host_id, expected_account, &pin)
}

/// The record a verified pin makes for a proposed target, or why it is not
/// the one the caller expected. Kept apart from the dial so tests use the
/// same comparison with a pin fixture.
fn proposed_pin(
    target: &str,
    label: &str,
    expected_host_id: &str,
    expected_account: &str,
    pin: &[u8],
) -> Result<Host, Error> {
    let host = Host::new(target, label, pin)?;
    if host.host_id() != expected_host_id || host.account() != expected_account {
        return Err(Error::Identity);
    }
    Ok(host)
}

/// Run on the background executor. The saved device a command line named by
/// its label or its address. A name that answers to one device's label and
/// another's address is refused rather than guessed, because the two are
/// different devices.
pub(crate) fn resolve(device: &str) -> Result<Host, Error> {
    resolve_in(&load()?, device)
}

pub(crate) fn resolve_in(hosts: &[Host], device: &str) -> Result<Host, Error> {
    let mut matches = hosts
        .iter()
        .filter(|host| host.label == device || host.target == device);
    let found = matches.next().ok_or(Error::Missing)?;
    if matches.next().is_some() {
        return Err(Error::Ambiguous);
    }
    Ok(found.clone())
}

/// One change to a saved device, applied under the catalog's lock so it reads
/// what is on disk now rather than what the window last saw. `Readdress`
/// replaces the record at its `target` with the `addressed` record a checked
/// address answered with, which `readdress` built. `ConfirmConnect` records
/// the person's answer to the question a readdress left: the next Connect
/// dials without asking again. The answer names the `decision` it was shown,
/// so a move that lands after the question was drawn is never answered by it.
/// `SetEnabled` switches one saved record off or back on without removing it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Mutation {
    ConfirmConnect {
        decision: Option<String>,
        target: String,
    },
    Forget {
        target: String,
    },
    Move {
        target: String,
        up: bool,
    },
    Readdress {
        addressed: Host,
        target: String,
    },
    Rename {
        label: String,
        target: String,
    },
    SetAutomatic {
        on: bool,
        target: String,
    },
    SetEnabled {
        on: bool,
        target: String,
    },
}

impl Mutation {
    /// The saved device this change is about.
    pub(crate) fn target(&self) -> &str {
        match self {
            Self::ConfirmConnect { target, .. }
            | Self::Forget { target }
            | Self::Move { target, .. }
            | Self::Readdress { target, .. }
            | Self::Rename { target, .. }
            | Self::SetAutomatic { target, .. }
            | Self::SetEnabled { target, .. } => target,
        }
    }

    /// Applies the change to `hosts`, the catalog as it was read, leaving it
    /// untouched on any refusal.
    fn apply(self, hosts: &mut Vec<Host>) -> Result<(), Error> {
        let index = hosts
            .iter()
            .position(|saved| saved.target == self.target())
            .ok_or(Error::Missing)?;
        match self {
            Self::ConfirmConnect { decision, .. } => {
                // The answer is the one the question asked for, or it is an
                // answer to a move that has since been replaced: the record
                // keeps its question and the person answers the newest one
                // at the address it names now (#1469).
                if hosts[index].decision != decision {
                    return Err(Error::Decision);
                }
                hosts[index].unconfirmed = false;
            }
            Self::Forget { .. } => {
                hosts.remove(index);
            }
            // The ends of the list have nothing to trade with, so a move from
            // one changes nothing rather than failing.
            Self::Move { up, .. } => {
                let other = if up {
                    index.checked_sub(1)
                } else {
                    Some(index + 1).filter(|next| *next < hosts.len())
                };
                if let Some(other) = other {
                    hosts.swap(index, other);
                }
            }
            Self::Readdress { addressed, .. } => {
                let readdressed = hosts[index].readdressed(addressed)?;
                if hosts
                    .iter()
                    .enumerate()
                    .any(|(other, saved)| other != index && readdressed.conflicts(saved))
                {
                    return Err(Error::Conflict);
                }
                hosts[index] = readdressed;
            }
            Self::Rename { label, .. } => {
                let renamed = hosts[index].renamed(&label)?;
                if hosts
                    .iter()
                    .enumerate()
                    .any(|(other, saved)| other != index && renamed.conflicts(saved))
                {
                    return Err(Error::Conflict);
                }
                hosts[index] = renamed;
            }
            Self::SetAutomatic { on, .. } => {
                // The move turned the automatic connection off because the new
                // address is a decision the person has not made yet. Turning it
                // back on before they answer would let the next launch be the
                // thing that acts on the move, which is what the pending record
                // exists to prevent. Turning it off is always allowed.
                if on && hosts[index].unconfirmed {
                    return Err(Error::Unconfirmed);
                }
                hosts[index].automatic = on;
            }
            // A disabled device keeps its automatic preference and the
            // question a readdress left; the switch only decides whether
            // Spaceport may open it at all, so switching it back on restores
            // exactly the device it was.
            Self::SetEnabled { on, .. } => {
                hosts[index].enabled = on;
            }
        }
        Ok(())
    }
}

/// Run on the background executor. Answers the catalog as it now stands, so the
/// window shows what was saved rather than what it asked for.
pub(crate) fn update(mutation: Mutation) -> Result<Vec<Host>, Error> {
    update_in(&directory()?, mutation)
}

/// Run on the background executor, under the catalog's own lock. The addresses
/// the catalog opens by itself, which are the only ones a saved layout may
/// name. A disabled device opens nothing, so its automatic preference is not
/// in force.
pub(super) fn automatic_targets(dir: &Path) -> Result<Vec<String>, Error> {
    Ok(read_hosts(dir)?
        .into_iter()
        .filter(|host| host.automatic_active())
        .map(|host| host.target)
        .collect())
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

/// Run on the background executor. Adds one record to the catalog in `dir`,
/// keeping the records already there, so the tests beside the saved layout
/// place a catalog without writing its shape themselves.
pub(super) fn save_in(dir: &Path, host: &Host) -> Result<(), Error> {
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

fn update_in(dir: &Path, mutation: Mutation) -> Result<Vec<Host>, Error> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    if !check_directory(dir)? {
        return Err(Error::UnsafePath);
    }
    // The same lock adds take, so a change applies to the records on disk and
    // another window's save is never overwritten with an older list.
    let lock = fs::File::open(dir)?;
    lock.lock()?;
    let mut hosts = read_hosts(dir)?;
    // The device this change is about, and whether the change removes it from
    // what a restart may open: a forgotten device leaves the catalog, and a
    // disabled one stays in it and is never opened.
    let forgets = matches!(&mutation, Mutation::Forget { .. });
    let disables = matches!(&mutation, Mutation::SetEnabled { on: false, .. });
    let forgotten = mutation.target().to_owned();
    // A readdress moves the device's saved layout with it: the layout belongs
    // to the device, not to the address it was saved under.
    let readdressed = match &mutation {
        Mutation::Readdress { addressed, target } => {
            Some((target.clone(), addressed.target.clone()))
        }
        _ => None,
    };
    // Every refusal above and in `apply` happens before this write, so a
    // duplicate label, a missing device or an unreadable catalog leaves the
    // previous configuration exactly as it was.
    mutation.apply(&mut hosts)?;
    spaceport_state_file::write(&dir.join(FILE), &hosts)?;
    if forgets || disables {
        // The catalog no longer opens the device, so the layout a quit left
        // for it can open nowhere. The change above already stands and this
        // record is only read back for a saved device, so a layout that cannot
        // be rewritten is reported rather than undoing a saved change.
        if let Err(error) = super::restore::forget_in(dir, &forgotten) {
            tracing::info!(%error, "Rex restore layout not pruned");
        }
    }
    if let Some((from, to)) = readdressed
        && let Err(error) = super::restore::readdress_in(dir, &from, &to)
    {
        tracing::info!(%error, "Rex restore layout not moved");
    }
    Ok(hosts)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "2026-12-14: invalid fixture data and child panics must fail the test"
)]
mod tests;
