//! `deck`: the opt-in Stream Deck+ starter profile for Decker, written by
//! this process from the files it writes alone. Nothing here asks the app,
//! opens a socket, starts a process or touches HID: the installer reads the
//! running Spaceport's two bounded answers (`window list --json`, `ui
//! --help`) through the executable the button will run, and writes files.
//!
//! The profile is one Decker page with one button, `Overview`. Its action is
//! a shell command naming the Spaceport executable at its absolute path with
//! explicit argv: `window focus ID`, then `ui panel overview --window ID`.
//! Decker stays the sole HID owner and reloads the file on its own; removing
//! the profile returns the config a person had before and changes nothing
//! else.
mod error;
#[cfg(test)]
mod tests;

pub use error::Error;

use super::{Context, Output, exit};
use crate::cli::control::{DeckCommand, DeckOptions};
use crate::i18n::fl;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// The page and the one button the starter profile carries.
const PAGE: &str = "main";
const BUTTON: &str = "Overview";
/// Appended to the config path: the config as it was before install, byte for
/// byte, and the record of what the install wrote.
const BACKUP_SUFFIX: &str = ".spaceport-backup";
const RECORD_SUFFIX: &str = ".spaceport-installed.json";

/// What `deck` does, with the context carrying `--window` and `--json`.
pub(in crate::control::client) fn deck(
    command: DeckCommand,
    context: &Context,
) -> crate::Result<Output> {
    match command {
        DeckCommand::Preview(options) => preview(&options, context.window, &Run),
        DeckCommand::Install(options) => install(&options, context.window, &Run),
        DeckCommand::Uninstall { config } => uninstall(config.as_deref()),
    }
}

/// One window as `spaceport window list --json` prints it.
#[derive(Debug, Deserialize)]
struct WindowRow {
    id: u64,
    #[serde(default)]
    active: bool,
}

/// What the install wrote, kept beside the config so an uninstall can tell an
/// untouched profile from one a person edited.
#[derive(Debug, Serialize, Deserialize)]
struct Record {
    /// The digest of the profile bytes as install wrote them, lower-case hex.
    sha256: String,
    /// Whether an earlier config was kept at the backup path.
    backup: bool,
    /// The executable the button runs, as written into the profile.
    app: String,
    /// The window the Overview button opens.
    window: u64,
}

/// What the installer asks a Spaceport executable: bounded reads that exit
/// without touching a window. Tests bring their own answers.
trait Ask {
    /// Runs `app` with `args`, answering whether it exited successfully and
    /// what it printed, or why it could not be run at all.
    fn run(&self, app: &Path, args: &[&str]) -> std::io::Result<(bool, String)>;
}

/// The real executable: `spaceport` spawned through `spaceport-client`'s
/// command builder, so no console window opens on Windows.
struct Run;

impl Ask for Run {
    fn run(&self, app: &Path, args: &[&str]) -> std::io::Result<(bool, String)> {
        let output = spaceport_client::new_command(app)
            .args(args)
            .stdin(Stdio::null())
            .output()?;
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        if !output.status.success() {
            text.push_str(&String::from_utf8_lossy(&output.stderr));
        }
        Ok((output.status.success(), text))
    }
}

/// Every file an install would write, worked out and checked before any of
/// them is touched.
struct Plan {
    config: PathBuf,
    backup: PathBuf,
    record: PathBuf,
    profile: String,
    app: PathBuf,
    window: u64,
    /// Whether a config was already there to keep when the install was
    /// planned. Read once, so what the answer says stays true after the
    /// profile replaces the config.
    kept: bool,
}

impl Plan {
    /// Whether a config was already there to keep before the profile replaced
    /// it.
    fn keeps_existing(&self) -> bool {
        self.kept
    }

    /// The planned files as one JSON document for a program.
    fn data(&self, dry_run: bool) -> serde_json::Value {
        json!({
            "dry_run": dry_run,
            "config": self.config.display().to_string(),
            "backup": self.keeps_existing().then(|| self.backup.display().to_string()),
            "record": self.record.display().to_string(),
            "app": self.app.display().to_string(),
            "window": self.window,
            "profile": self.profile,
        })
    }

    /// What a preview says about the files, before the profile itself.
    fn preview_text(&self) -> String {
        let mut text = fl!("deck-preview-title");
        text.push('\n');
        text.push_str(&fl!(
            "deck-preview-write",
            config = self.config.display().to_string(),
            window = self.window,
            app = self.app.display().to_string()
        ));
        text.push('\n');
        text.push_str(&self.backup_line(true));
        text.push('\n');
        text.push_str(&fl!(
            "deck-preview-run",
            config = self.config.display().to_string()
        ));
        text.push_str("\n\n");
        text.push_str(&self.profile);
        text
    }

    /// What an install says about the files it wrote.
    fn installed_text(&self) -> String {
        let mut text = fl!(
            "deck-installed",
            config = self.config.display().to_string(),
            window = self.window,
            app = self.app.display().to_string()
        );
        text.push('\n');
        text.push_str(&self.backup_line(false));
        text.push('\n');
        text.push_str(&fl!(
            "deck-installed-run",
            config = self.config.display().to_string()
        ));
        text
    }

    /// The backup sentence, as a preview states it or as an install did it.
    fn backup_line(&self, preview: bool) -> String {
        let backup = self.backup.display().to_string();
        match (self.keeps_existing(), preview) {
            (true, true) => fl!("deck-preview-backup", backup = backup),
            (true, false) => fl!("deck-installed-backup", backup = backup),
            (false, true) => fl!("deck-preview-fresh"),
            (false, false) => fl!("deck-installed-fresh"),
        }
    }
}

/// `deck preview`: work out the install and print it, writing nothing.
fn preview(options: &DeckOptions, window: Option<u64>, ask: &dyn Ask) -> crate::Result<Output> {
    let plan = plan(options, window, ask)?;
    Output::data(plan.preview_text(), &plan.data(true))
}

/// `deck install`: keep the existing config byte-for-byte, write the profile,
/// and record what was written.
fn install(options: &DeckOptions, window: Option<u64>, ask: &dyn Ask) -> crate::Result<Output> {
    let plan = plan(options, window, ask)?;
    check_destinations(&plan)?;
    ensure_parent(&plan.config, "create the directory")?;
    let kept = plan.keeps_existing();
    let permissions = kept.then(|| permissions_of(&plan.config)).transpose()?;
    if kept {
        copy_verified(&plan.config, &plan.backup)?;
    }
    write_atomic(&plan.config, plan.profile.as_bytes())?;
    if let Err(error) = keep_permissions(&plan.config, permissions.as_ref()) {
        undo(&plan, kept);
        return Err(error);
    }
    let record = Record {
        sha256: digest(plan.profile.as_bytes()),
        backup: kept,
        app: plan.app.display().to_string(),
        window: plan.window,
    };
    if let Err(error) = write_atomic(&plan.record, &record_bytes(&record)?) {
        // The profile is in place but not recorded: put back what was there,
        // so a second install can never copy the starter profile over the
        // one backup the person's own config was kept in.
        undo(&plan, kept);
        return Err(error);
    }
    Output::data(plan.installed_text(), &plan.data(false))
}

/// Refuses a backup or record path that exists and is not a plain file: a
/// directory there would fail after the config was already replaced.
fn check_destinations(plan: &Plan) -> crate::Result<()> {
    for path in [&plan.backup, &plan.record] {
        if path.exists() && !path.is_file() {
            return Err(Error::Destination { path: path.clone() }.into());
        }
    }
    Ok(())
}

/// Puts back the config as it was before install, best effort, after the
/// record could not be written.
fn undo(plan: &Plan, kept: bool) {
    if kept {
        let _ = copy_verified(&plan.backup, &plan.config);
        let _ = remove(&plan.backup);
    } else {
        let _ = remove(&plan.config);
    }
}

/// `deck uninstall`: restore what was there before, but only while the live
/// config still matches what install wrote. An edited config is kept and the
/// conflict reported (exit 1) with the backup's own path.
fn uninstall(config: Option<&Path>) -> crate::Result<Output> {
    let config = config_path(config)?;
    let record_path = sidecar(&config, RECORD_SUFFIX);
    let backup = sidecar(&config, BACKUP_SUFFIX);
    if !record_path.is_file() {
        return Err(Error::NotInstalled { config }.into());
    }
    let record = read_record(&record_path)?;
    // A config that is gone no longer matches what install wrote: it is a
    // conflict too, and restoring the backup would be acting on a file a
    // person removed.
    let live = match std::fs::read(&config) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(source) => {
            return Err(Error::Io {
                action: "read",
                path: config,
                source,
            }
            .into());
        }
    };
    if !live
        .as_deref()
        .is_some_and(|bytes| digest(bytes) == record.sha256)
    {
        return Ok(conflict(&config, &backup, record.backup));
    }
    let restored = record.backup;
    if restored {
        copy_verified(&backup, &config)?;
        remove(&backup)?;
    } else {
        remove(&config)?;
    }
    remove(&record_path)?;
    let text = if restored {
        fl!(
            "deck-restored",
            config = config.display().to_string(),
            backup = backup.display().to_string()
        )
    } else {
        fl!("deck-removed", config = config.display().to_string())
    };
    Output::data(
        text,
        &json!({
            "config": config.display().to_string(),
            "restored": restored,
            "backup": restored.then(|| backup.display().to_string()),
        }),
    )
}

/// The report for a live config a person edited since install: the file stays
/// as they left it, and the backup stays where it is.
fn conflict(config: &Path, backup: &Path, had_backup: bool) -> Output {
    let mut text = fl!("deck-conflict-title", config = config.display().to_string());
    text.push('\n');
    text.push_str(&if had_backup {
        fl!(
            "deck-conflict-backup",
            backup = backup.display().to_string()
        )
    } else {
        fl!("deck-conflict-fresh")
    });
    Output {
        text,
        json: json!({
            "conflict": true,
            "config": config.display().to_string(),
            "backup": had_backup.then(|| backup.display().to_string()),
        }),
        status: exit::REFUSED,
        stderr: String::new(),
    }
}

/// Works out every file an install would touch and checks everything that can
/// refuse it, before one byte is written.
fn plan(options: &DeckOptions, window: Option<u64>, ask: &dyn Ask) -> crate::Result<Plan> {
    let config = config_path(options.config.as_deref())?;
    let record = sidecar(&config, RECORD_SUFFIX);
    if record.is_file() {
        return Err(Error::AlreadyInstalled { config }.into());
    }
    // A backup with no record is what an install that stopped between its
    // writes leaves behind: installing again would copy the starter profile
    // over the person's own config, so it is refused until they decide.
    let backup = sidecar(&config, BACKUP_SUFFIX);
    if backup.is_file() {
        return Err(Error::OrphanBackup { backup, config }.into());
    }
    let app = app_path(options.app.as_deref())?;
    if !app.is_file() {
        return Err(Error::AppMissing { app }.into());
    }
    probe(&app, ask)?;
    let window = window_of(&app, window, ask)?;
    let profile = profile(&app, window);
    Ok(Plan {
        backup: sidecar(&config, BACKUP_SUFFIX),
        record: sidecar(&config, RECORD_SUFFIX),
        kept: config.is_file(),
        config,
        profile,
        app,
        window,
    })
}

/// The config path: the one named, made absolute so it means the same
/// wherever Decker is run from, else Decker's own for this platform.
fn config_path(explicit: Option<&Path>) -> crate::Result<PathBuf> {
    if let Some(path) = explicit {
        return absolute(path);
    }
    default_config().ok_or_else(|| Error::NoHome.into())
}

/// `path` made absolute against this process's directory, as the installer
/// must write it: Decker runs the button command from its own directory.
fn absolute(path: &Path) -> crate::Result<PathBuf> {
    std::path::absolute(path).map_err(|source| {
        Error::Io {
            action: "resolve",
            path: path.to_path_buf(),
            source,
        }
        .into()
    })
}

/// Decker's default config on this machine: read from the environment.
fn default_config() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(default_in(
        &home,
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        cfg!(target_os = "macos"),
    ))
}

/// Decker's own default config path: on macOS under
/// `~/Library/Application Support/decker`, elsewhere under
/// `$XDG_CONFIG_HOME/decker` or `~/.config/decker` (Decker's README).
fn default_in(home: &Path, xdg: Option<PathBuf>, macos: bool) -> PathBuf {
    if macos {
        home.join("Library/Application Support/decker/config.toml")
    } else {
        xdg.unwrap_or_else(|| home.join(".config"))
            .join("decker/config.toml")
    }
}

/// The executable the profile's button runs: the one named, made absolute,
/// else this one.
fn app_path(explicit: Option<&Path>) -> crate::Result<PathBuf> {
    if let Some(path) = explicit {
        return absolute(path);
    }
    std::env::current_exe().map_err(|source| {
        Error::Io {
            action: "find",
            path: PathBuf::from("this executable"),
            source,
        }
        .into()
    })
}

/// Whether `app` can show Overview: its `ui --help` names the panel command.
fn probe(app: &Path, ask: &dyn Ask) -> crate::Result<()> {
    let missing = || Error::FeatureMissing {
        app: app.to_path_buf(),
    };
    let (ok, text) = ask.run(app, &["ui", "--help"]).map_err(|_| missing())?;
    if !ok || !text.contains("panel") || !text.contains("overview") {
        return Err(missing().into());
    }
    Ok(())
}

/// The window the Overview button opens: the one named, else the active one
/// or the only one `app` reports.
fn window_of(app: &Path, explicit: Option<u64>, ask: &dyn Ask) -> crate::Result<u64> {
    if let Some(id) = explicit {
        return Ok(id);
    }
    let unavailable = || Error::WindowsUnavailable {
        app: app.to_path_buf(),
    };
    let (ok, text) = ask
        .run(app, &["window", "list", "--json"])
        .map_err(|_| unavailable())?;
    if !ok {
        return Err(unavailable().into());
    }
    let rows: Vec<WindowRow> =
        serde_json::from_str(&text).map_err(|_| Error::WindowsUnreadable {
            app: app.to_path_buf(),
        })?;
    pick(&rows)
}

/// The window a starter profile binds: the active one, or the only one. Many
/// windows with none active is refused rather than guessed.
fn pick(rows: &[WindowRow]) -> crate::Result<u64> {
    if let Some(active) = rows.iter().find(|row| row.active) {
        return Ok(active.id);
    }
    match rows {
        [] => Err(Error::WindowNone.into()),
        [one] => Ok(one.id),
        many => Err(Error::WindowMany { count: many.len() }.into()),
    }
}

/// The starter Decker config: one page, one Overview button, and a command
/// that names the executable at its absolute path with explicit argv.
fn profile(app: &Path, window: u64) -> String {
    let exe = quoted(app);
    let command =
        format!("{exe} window focus {window} && {exe} ui panel overview --window {window}");
    format!(
        "# Spaceport's Stream Deck+ starter profile, written by `spaceport deck install`.\n\
         # One button opens Spaceport's Overview; Decker remains the only HID owner.\n\
         # Decker reloads this file on its own; `spaceport deck uninstall` puts back\n\
         # the config that was here before, and changes nothing else.\n\
         \n\
         [device]\n\
         brightness = 75\n\
         serial = \"auto\"\n\
         \n\
         [pages.{page}]\n\
         label = \"Spaceport\"\n\
         \n\
         [[pages.{page}.buttons]]\n\
         position = 0\n\
         label = \"{label}\"\n\
         action = {{ type = \"shell\", command = \"{command}\" }}\n",
        page = PAGE,
        label = BUTTON,
        command = toml_basic(&command),
    )
}

/// `text` as the inside of one TOML basic string: a backslash or a double
/// quote is escaped, and any other control character becomes a `\uXXXX`
/// escape, so a path with an apostrophe, a quote or a backslash in it
/// survives the round trip into the profile Decker reads.
fn toml_basic(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {
                out.push_str(&format!("\\u{:04X}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// `path` as one POSIX shell word: single-quoted, with an apostrophe written
/// as `'\''` so no character in it can split or expand.
fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\'', "'\\''");
    format!("'{text}'")
}

/// `path` with `suffix` appended to its whole name.
fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// The lower-case hex SHA-256 of `bytes`.
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The record's bytes, pretty-printed JSON with a trailing newline.
fn record_bytes(record: &Record) -> crate::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(record)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// The record at `path`, read and parsed.
fn read_record(path: &Path) -> crate::Result<Record> {
    let bytes = std::fs::read(path).map_err(|source| Error::Io {
        action: "read",
        path: path.to_path_buf(),
        source,
    })?;
    let unreadable = || Error::Io {
        action: "read",
        path: path.to_path_buf(),
        source: std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "the Spaceport deck record is not readable",
        ),
    };
    serde_json::from_slice(&bytes).map_err(|_| unreadable().into())
}

/// Creates `path`'s directory, if it has one and it is not there yet.
fn ensure_parent(path: &Path, action: &'static str) -> crate::Result<()> {
    let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    else {
        return Ok(());
    };
    std::fs::create_dir_all(parent).map_err(|source| {
        Error::Io {
            action,
            path: parent.to_path_buf(),
            source,
        }
        .into()
    })
}

/// Copies `from` to `to`, keeps `from`'s own permissions on the copy, and
/// proves the bytes arrived: the copy must read back equal, so a backup is
/// never reported that a later read cannot restore. Decker keeps its config
/// owner-only because it may hold credentials, and a copy a person made wider
/// than that would expose them.
fn copy_verified(from: &Path, to: &Path) -> crate::Result<()> {
    let bytes = std::fs::read(from).map_err(|source| Error::Io {
        action: "read",
        path: from.to_path_buf(),
        source,
    })?;
    let permissions = permissions_of(from)?;
    write_atomic(to, &bytes)?;
    std::fs::set_permissions(to, permissions).map_err(|source| Error::Io {
        action: "set permissions on",
        path: to.to_path_buf(),
        source,
    })?;
    let back = std::fs::read(to).map_err(|source| Error::Io {
        action: "read",
        path: to.to_path_buf(),
        source,
    })?;
    if back != bytes {
        return Err(Error::Io {
            action: "verify",
            path: to.to_path_buf(),
            source: std::io::Error::other("the copy differs from its source"),
        }
        .into());
    }
    Ok(())
}

/// The permissions `path` carries now.
fn permissions_of(path: &Path) -> crate::Result<std::fs::Permissions> {
    std::fs::metadata(path)
        .map(|meta| meta.permissions())
        .map_err(|source| {
            Error::Io {
                action: "read the permissions of",
                path: path.to_path_buf(),
                source,
            }
            .into()
        })
}

/// Gives `path` the permissions `kept` names — the ones the config had before
/// the install — or owner-only when there were none, as Decker creates its
/// own config.
fn keep_permissions(path: &Path, kept: Option<&std::fs::Permissions>) -> crate::Result<()> {
    let set = match kept {
        Some(permissions) => std::fs::set_permissions(path, permissions.clone()),
        None => owner_only(path),
    };
    set.map_err(|source| {
        Error::Io {
            action: "set permissions on",
            path: path.to_path_buf(),
            source,
        }
        .into()
    })
}

/// Owner-only, as Decker creates its config: nothing in the profile is a
/// secret, but the file a person reads expects the config to be theirs alone.
#[cfg(unix)]
fn owner_only(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}

/// Windows has no owner-only mode here: the file keeps what the directory
/// gives it.
#[cfg(not(unix))]
fn owner_only(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Writes `bytes` to `path` through a sibling temporary file and a rename, so
/// a reader never sees half a config.
fn write_atomic(path: &Path, bytes: &[u8]) -> crate::Result<()> {
    let temporary = sidecar(path, ".spaceport-part");
    write_part(&temporary, bytes).map_err(|source| Error::Io {
        action: "write",
        path: temporary.clone(),
        source,
    })?;
    if let Err(source) = std::fs::rename(&temporary, path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(Error::Io {
            action: "write",
            path: path.to_path_buf(),
            source,
        }
        .into());
    }
    Ok(())
}

/// Writes the temporary file the rename will put in place. On Unix it is
/// created owner-only before any byte is written, so the profile is never
/// briefly wider than the config it stands in for or the caller then sets.
#[cfg(unix)]
fn write_part(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)
}

/// Elsewhere the temporary file takes what the directory gives it.
#[cfg(not(unix))]
fn write_part(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, bytes)
}

/// Removes `path`, saying which file refused.
fn remove(path: &Path) -> crate::Result<()> {
    std::fs::remove_file(path).map_err(|source| {
        Error::Io {
            action: "remove",
            path: path.to_path_buf(),
            source,
        }
        .into()
    })
}
