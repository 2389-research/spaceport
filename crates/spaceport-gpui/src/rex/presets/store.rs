//! The private preset file: one bounded read, and one guarded change at a time.
//!
//! The file holds only preset names, a saved device binding, a directory,
//! agent arguments and environment references. A change validates every record
//! before the atomic replace, so a bad edit leaves the previous file as it was.

use super::{DeviceRef, Error, Local, MAX_PRESETS, Machine, Preset, Preview, SCHEMA};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
};

const FILE: &str = "rex-presets.json";
const MAX_BYTES: u64 = 512 * 1024;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    #[serde(default = "schema")]
    schema: u32,
    #[serde(default)]
    presets: Vec<Preset>,
}

fn schema() -> u32 {
    SCHEMA
}

fn directory() -> Result<PathBuf, Error> {
    crate::preferences::state_dir()
        .filter(|dir| dir.is_absolute())
        .ok_or(Error::UnsafePath)
}

/// Run on the background executor. A missing file is an empty list.
pub(crate) fn load() -> Result<Vec<Preset>, Error> {
    load_from(&directory()?)
}

/// The preset named `name` as it would launch: its saved device resolved to
/// the catalog's label, and each requested step marked supported or not.
pub(crate) fn resolve(name: &str) -> Result<Preview, Error> {
    let hosts = crate::rex::hosts::load()?;
    let devices: Vec<DeviceRef<'_>> = hosts
        .iter()
        .map(|host| DeviceRef {
            label: &host.label,
            target: &host.target,
        })
        .collect();
    resolve_in(&directory()?, name, &devices, &Machine::here())
}

/// The same preview from one private directory and the answers a test gives.
/// Reading is all it does: no command that previews a preset writes one.
fn resolve_in(
    dir: &Path,
    name: &str,
    devices: &[DeviceRef<'_>],
    local: &dyn Local,
) -> Result<Preview, Error> {
    let presets = load_from(dir)?;
    let preset = presets
        .iter()
        .find(|preset| preset.name == name)
        .ok_or(Error::Missing)?;
    Ok(preset.preview(devices, local))
}

/// Run on the background executor. Refuses a name another preset already uses.
pub(crate) fn add(preset: Preset) -> Result<(), Error> {
    add_in(&directory()?, preset)
}

/// Run on the background executor. Replaces the named preset in its place.
pub(crate) fn edit(preset: Preset) -> Result<(), Error> {
    edit_in(&directory()?, preset)
}

/// Run on the background executor. Removes only the named preset.
pub(crate) fn remove(name: &str) -> Result<(), Error> {
    remove_in(&directory()?, name)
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

fn ensure_directory(dir: &Path) -> Result<(), Error> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    if !check_directory(dir)? {
        return Err(Error::UnsafePath);
    }
    Ok(())
}

fn load_from(dir: &Path) -> Result<Vec<Preset>, Error> {
    if !check_directory(dir)? {
        return Ok(Vec::new());
    }
    read_presets(dir)
}

fn read_presets(dir: &Path) -> Result<Vec<Preset>, Error> {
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
    let Saved { schema, presets } = serde_json::from_slice(&bytes)?;
    if schema != SCHEMA {
        return Err(Error::Schema {
            expected: SCHEMA,
            found: schema,
        });
    }
    if presets.len() > MAX_PRESETS {
        return Err(Error::Limit);
    }
    for (index, preset) in presets.iter().enumerate() {
        preset.validate()?;
        if presets[..index]
            .iter()
            .any(|saved| saved.name == preset.name)
        {
            return Err(Error::Conflict);
        }
    }
    Ok(presets)
}

fn add_in(dir: &Path, preset: Preset) -> Result<(), Error> {
    preset.validate()?;
    ensure_directory(dir)?;
    // The catalog inode changes on every atomic replace. Lock its stable
    // directory across the read and write so parallel adds keep both records.
    let lock = fs::File::open(dir)?;
    lock.lock()?;
    let mut presets = read_presets(dir)?;
    if presets.iter().any(|saved| saved.name == preset.name) {
        return Err(Error::Conflict);
    }
    if presets.len() >= MAX_PRESETS {
        return Err(Error::Limit);
    }
    presets.push(preset);
    write_presets(dir, &presets)
}

fn edit_in(dir: &Path, preset: Preset) -> Result<(), Error> {
    preset.validate()?;
    ensure_directory(dir)?;
    let lock = fs::File::open(dir)?;
    lock.lock()?;
    let mut presets = read_presets(dir)?;
    let at = presets
        .iter()
        .position(|saved| saved.name == preset.name)
        .ok_or(Error::Missing)?;
    presets[at] = preset;
    write_presets(dir, &presets)
}

fn remove_in(dir: &Path, name: &str) -> Result<(), Error> {
    ensure_directory(dir)?;
    let lock = fs::File::open(dir)?;
    lock.lock()?;
    let mut presets = read_presets(dir)?;
    let at = presets
        .iter()
        .position(|preset| preset.name == name)
        .ok_or(Error::Missing)?;
    presets.remove(at);
    write_presets(dir, &presets)
}

fn write_presets(dir: &Path, presets: &[Preset]) -> Result<(), Error> {
    let saved = Saved {
        schema: SCHEMA,
        presets: presets.to_vec(),
    };
    spaceport_state_file::write(&dir.join(FILE), &saved)?;
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "2026-12-18: invalid fixture bytes and a refused write must fail the test"
)]
mod tests;
