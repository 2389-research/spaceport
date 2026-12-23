// ABOUTME: Save the verified Rex layout a restart should open, and check it before opening.
// ABOUTME: Keep a versioned, bounded record of native IDs and labels, never terminal contents or keys.
use super::{Health, Key, Monitor, Observation, hosts::Host};
use crate::menu::devices::RexDevices;
use gpui::App;
use serde::{Deserialize, Serialize};
use spaceport_client::text::unsafe_char;
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
};

const FILE: &str = "rex-restore.json";
/// The schema name and version every record declares, so a reader refuses a
/// shape it does not know instead of guessing at one.
pub(crate) const SCHEMA: &str = "rex.restore.v1";
const MAX_BYTES: u64 = 64 * 1024;
/// The same room as the device catalog: every opted-in device may be on screen
/// when the app quits, and the byte limit still bounds the file.
const MAX_DEVICES: usize = 64;
const MAX_ID_BYTES: usize = 256;
const MAX_LABEL_CHARS: usize = 256;

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("The saved Rex layout could not be read")]
    Corrupt,
    #[error("The saved Rex layout names one device twice")]
    Duplicate,
    #[error("The saved Rex layout holds invalid details")]
    Invalid,
    #[error("Could not access the saved Rex layout")]
    Io(#[from] io::Error),
    #[error("Too many saved Rex layouts")]
    Limit,
    #[error("Could not read or save the Rex layout")]
    State(#[from] spaceport_state_file::Error),
    #[error("The saved Rex layout is not private")]
    UnsafePath,
    #[error("A newer Spaceport saved this Rex layout")]
    Unsupported,
}

/// The layout a quit leaves for the next launch. It names the devices the
/// user opted into and the pane each one was on, by the native IDs and labels
/// the verified roster reported, so a restart can check an ID still means the
/// terminal it did. It holds no terminal contents, pending keys, secrets or
/// connection tickets, and there is nowhere in it to put any.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Record {
    pub(crate) devices: Vec<Saved>,
    /// Unix seconds of the save, which only orders records for a reader.
    pub(crate) saved_at: u64,
    pub(crate) schema: String,
}

/// One device's last verified pane: the workspace, tab and split it was in.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Saved {
    /// The block ID of the pane the user was in.
    pub(crate) pane: String,
    /// The block's own label at the save, checked like the session's.
    pub(crate) pane_label: String,
    /// Rows of history the pane was scrolled back from its live bottom. Zero
    /// is the live bottom, which is the default a new pane opens at.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) scroll: u32,
    /// The server window (tab) ID holding the pane.
    pub(crate) tab: String,
    /// The saved Rex device this layout belongs to.
    pub(crate) target: String,
    /// The Rex session ID the pane belonged to.
    pub(crate) workspace: String,
    /// The session's own label at the save. A reused ID answers to another
    /// label, which is what tells the two apart without a server generation.
    pub(crate) workspace_label: String,
}

/// What a fresh verified roster makes of the layout a quit saved. Every
/// answer but [`Self::Open`] leaves the device untouched: no replacement is
/// created, and no input is sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Resume {
    /// No record names this device.
    None,
    /// The recorded workspace, tab and split all still answer to the labels
    /// the save recorded, so the pane can come back where it left.
    Open { key: Key, scroll: u32 },
    /// The workspace, tab or pane the record names is gone.
    Missing,
    /// A native ID now belongs to another terminal, so nothing opens until
    /// the user chooses a pane.
    Replaced,
}

impl Record {
    /// The layout saved for `target`, if a quit saved one.
    pub(crate) fn saved(&self, target: &str) -> Option<&Saved> {
        self.devices.iter().find(|saved| saved.target == target)
    }

    /// Asks a fresh roster whether this device's saved pane can be opened
    /// again. The workspace, tab and pane must answer to both the IDs and the
    /// labels the save recorded, so IDs a restarted server reused for other
    /// terminals are refused rather than opened.
    pub(crate) fn resume(&self, target: &str, observation: &Observation) -> Resume {
        let Some(saved) = self.saved(target) else {
            return Resume::None;
        };
        let Some(space) = observation
            .spaces
            .iter()
            .find(|space| space.id.as_ref() == saved.workspace)
        else {
            return Resume::Missing;
        };
        if labelled_elsewhere(&saved.workspace_label, &space.label) {
            return Resume::Replaced;
        }
        let Some(tab) = space
            .tabs
            .iter()
            .find(|tab| tab.id.as_deref() == Some(saved.tab.as_str()))
        else {
            return Resume::Missing;
        };
        let Some(pane) = tab
            .panes
            .iter()
            .find(|pane| pane.key.1.as_ref() == saved.pane)
        else {
            return Resume::Missing;
        };
        let Some(row) = observation.rows.iter().find(|row| row.key == pane.key) else {
            return Resume::Missing;
        };
        if labelled_elsewhere(&saved.pane_label, &row.label) {
            return Resume::Replaced;
        }
        Resume::Open {
            key: pane.key.clone(),
            scroll: saved.scroll,
        }
    }

    fn validate(&self) -> Result<(), Error> {
        if self.schema != SCHEMA {
            return Err(Error::Unsupported);
        }
        if self.devices.len() > MAX_DEVICES {
            return Err(Error::Limit);
        }
        for (index, saved) in self.devices.iter().enumerate() {
            saved.validate()?;
            if self.devices[..index]
                .iter()
                .any(|other| other.target == saved.target)
            {
                return Err(Error::Duplicate);
            }
        }
        Ok(())
    }
}

impl Saved {
    /// Whether the fields name a place a roster can still answer for. A label
    /// the server reported as empty stays empty here and is no evidence, so
    /// the ID alone identifies the pane.
    fn validate(&self) -> Result<(), Error> {
        let id = |value: &str| {
            !value.trim().is_empty()
                && value.len() <= MAX_ID_BYTES
                && value.trim() == value
                && !value.chars().any(unsafe_char)
        };
        let label = |value: &str| {
            value.chars().count() <= MAX_LABEL_CHARS && !value.chars().any(unsafe_char)
        };
        if [&self.target, &self.workspace, &self.tab, &self.pane]
            .into_iter()
            .any(|field| !id(field))
            || !label(&self.workspace_label)
            || !label(&self.pane_label)
        {
            return Err(Error::Invalid);
        }
        Ok(())
    }
}

/// Whether a label the save recorded disagrees with the one the roster
/// reports now. An empty recorded label is no evidence either way.
fn labelled_elsewhere(saved: &str, current: &str) -> bool {
    !saved.is_empty() && saved != current
}

impl Monitor {
    /// Keep the offset until the matching attachment shows its first live frame.
    pub(crate) fn hold_restore_scroll(&mut self, key: &Key, offset: u32) {
        self.restore_scroll = Some((key.clone(), offset));
    }
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

fn directory() -> Result<PathBuf, Error> {
    crate::preferences::state_dir()
        .filter(|dir| dir.is_absolute())
        .ok_or(Error::UnsafePath)
}

/// The record a quit leaves behind: one entry per device that is opted in,
/// connected and verified. A device the user disconnected, one still
/// connecting, and one with automatic connection off or the device itself
/// disabled is absent, so a restart opens only what was really on screen. Run
/// on the UI thread, which owns this state; it reads only.
pub(crate) fn capture(cx: &App) -> Record {
    let devices = RexDevices::saved(cx)
        .iter()
        .filter(|host| host.automatic_active())
        .filter_map(|host| live(host, cx))
        .collect();
    Record {
        devices,
        saved_at: crate::rex::utc_seconds(),
        schema: SCHEMA.to_owned(),
    }
}

/// The pane one device's monitor has verified, when it has one. The monitor's
/// own selection is what counts: a device behind the one on screen keeps the
/// pane its user left it on, even while the window shows Herdr. A detached
/// block has no window to return to, so it is not recorded.
fn live(host: &Host, cx: &App) -> Option<Saved> {
    let monitor = Monitor::find(Some(&host.target), cx)?;
    if monitor.session.health() != Health::Live {
        return None;
    }
    let observation = monitor.observation.as_ref()?;
    let space = observation
        .spaces
        .iter()
        .find(|space| Some(&space.id) == monitor.selected.as_ref())?;
    let tab = space.tab()?;
    let key = tab.key();
    let window = tab.id.as_deref()?;
    let row = observation.rows.iter().find(|row| &row.key == key)?;
    let scroll = monitor
        .input
        .view(key)
        .and_then(|view| view.read(cx).history_offset())
        .and_then(|offset| u32::try_from(offset).ok())
        .unwrap_or(0);
    let saved = Saved {
        pane: key.1.as_ref().to_owned(),
        pane_label: row.label.clone(),
        scroll,
        tab: window.to_owned(),
        target: host.target.clone(),
        workspace: space.id.as_ref().to_owned(),
        workspace_label: space.label.clone(),
    };
    saved.validate().ok()?;
    Some(saved)
}

/// Run on the background executor. Replaces the record atomically, so a
/// forced exit during the write leaves the previous one whole.
pub(crate) fn save(record: &Record) -> Result<(), Error> {
    merge_in(&directory()?, record)
}

/// Run on the background executor, in the catalog's own directory. Saves the
/// layout a quit captured, reconciled with the catalog and the record as they
/// stand now, so a `rex devices` command another process ran during the
/// session is not undone by this write. The catalog's own lock is held across
/// that read and the one atomic replace, which is what makes its answer whole.
pub(crate) fn merge_in(dir: &Path, captured: &Record) -> Result<(), Error> {
    captured.validate()?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    if !check_directory(dir)? {
        return Err(Error::UnsafePath);
    }
    // The catalog inode changes on every atomic replace, so the stable
    // directory the catalog's own edits lock is what orders this read.
    let lock = fs::File::open(dir)?;
    lock.lock()?;
    let automatic = match super::hosts::automatic_targets(dir) {
        Ok(targets) => targets,
        Err(error) => {
            // A catalog this cannot read is no witness of a decision taken
            // elsewhere, so the captured layout is saved as a replace always
            // did rather than failing the save outright.
            tracing::info!(%error, "Rex device catalog not reconciled");
            return save_in(dir, captured);
        }
    };
    // A record another Spaceport wrote, or one the disk tore, is nothing to
    // restore: this save replaces it, as a replace always did.
    let disk = load_from(dir).unwrap_or(None);
    save_in(dir, &reconciled(captured, &automatic, disk))
}

/// The record this save writes: the captured entries for the devices the
/// catalog still opens by itself, and the entries on disk the capture never
/// named. An entry both name keeps the captured one, whose pane the running
/// app watched first hand, and a captured entry the catalog no longer opens is
/// stale evidence of a decision taken elsewhere. A disk entry the capture
/// never named outlives an automatic switch taken without the app (nothing
/// prunes it here); it never opens by itself, and a manual reconnect may
/// reopen its pane. The save's own stamp orders the merged record.
fn reconciled(captured: &Record, automatic: &[String], disk: Option<Record>) -> Record {
    let opened = |target: &str| automatic.iter().any(|address| address == target);
    let named = |target: &str| captured.devices.iter().any(|saved| saved.target == target);
    let mut devices: Vec<Saved> = captured
        .devices
        .iter()
        .filter(|saved| opened(&saved.target))
        .cloned()
        .collect();
    // A readdress moves the record to the new address and drops the stale one,
    // so this is what keeps the moved pane a capture never saw.
    for saved in disk.map(|record| record.devices).unwrap_or_default() {
        if !named(&saved.target) {
            devices.push(saved);
        }
    }
    // The record holds no more than this, and a full catalog merged with a full
    // record can outgrow it. Drop what the running app did not watch rather
    // than refusing the save, which would leave no layout at all.
    devices.truncate(MAX_DEVICES);
    Record {
        devices,
        saved_at: super::utc_seconds(),
        schema: SCHEMA.to_owned(),
    }
}

/// Run on the background executor. A missing record, one a newer Spaceport
/// wrote and one the disk tore are all "nothing to restore", which the next
/// save replaces; only a private path that moved is refused.
pub(crate) fn load() -> Result<Option<Record>, Error> {
    load_from(&directory()?)
}

/// Run on the background executor, in the catalog's own directory. Drops one
/// device's layout, so no restart looks for a pane it can no longer name, and
/// answers whether the record named it at all. A missing record, or one that
/// names no such device, has nothing to drop and is left as it is.
pub(crate) fn forget_in(dir: &Path, target: &str) -> Result<bool, Error> {
    let Some(mut record) = load_from(dir)? else {
        return Ok(false);
    };
    let before = record.devices.len();
    record.devices.retain(|saved| saved.target != target);
    if record.devices.len() == before {
        return Ok(false);
    }
    record.saved_at = super::utc_seconds();
    save_in(dir, &record)?;
    Ok(true)
}

/// Run on the background executor, in the catalog's own directory. Moves one
/// device's saved layout to the address it answers at now, so the next
/// restart offers the pane back instead of nothing. An entry that already sat
/// at `address` named the same server — the address step proved that — and is
/// dropped in favour of the one being moved. A missing record, or one that
/// names no such device, has nothing to move and is left as it is.
pub(crate) fn readdress_in(dir: &Path, target: &str, address: &str) -> Result<bool, Error> {
    if target == address {
        return Ok(false);
    }
    let Some(mut record) = load_from(dir)? else {
        return Ok(false);
    };
    if !record.devices.iter().any(|saved| saved.target == target) {
        return Ok(false);
    }
    record.devices.retain(|saved| saved.target != address);
    for saved in &mut record.devices {
        if saved.target == target {
            saved.target = address.to_owned();
        }
    }
    record.saved_at = super::utc_seconds();
    save_in(dir, &record)?;
    Ok(true)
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

fn load_from(dir: &Path) -> Result<Option<Record>, Error> {
    if !check_directory(dir)? {
        return Ok(None);
    }
    let path = dir.join(FILE);
    let meta = match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        result => result?,
    };
    if !meta.is_file() || meta.uid() != nix::unistd::geteuid().as_raw() || meta.mode() & 0o077 != 0
    {
        return Err(Error::UnsafePath);
    }
    let bytes = spaceport_state_file::read(&path, MAX_BYTES)?.ok_or(Error::UnsafePath)?;
    let record: Record = serde_json::from_slice(&bytes).map_err(|_| Error::Corrupt)?;
    record.validate()?;
    Ok(Some(record))
}

fn save_in(dir: &Path, record: &Record) -> Result<(), Error> {
    record.validate()?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    if !check_directory(dir)? {
        return Err(Error::UnsafePath);
    }
    spaceport_state_file::write(&dir.join(FILE), record)?;
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "2026-12-18: invalid fixture data and assertions must fail the test"
)]
pub(crate) mod tests;
