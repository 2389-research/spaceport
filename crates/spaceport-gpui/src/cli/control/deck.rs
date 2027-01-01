//! `deck`: the opt-in Stream Deck+ starter profile `spaceport deck` writes for
//! Decker, and the one button in it that opens Spaceport's Overview.
//!
//! Answered by this process from the files it writes alone: no Spaceport has
//! to run, no socket is opened and no HID is touched. Decker stays the sole
//! HID owner and reloads its config on its own; the button it runs is a
//! bounded `spaceport` command with an explicit executable path and argv.
use super::{Args, CliError, unknown};
use std::path::PathBuf;

/// What `deck` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeckCommand {
    /// Prints the starter profile and every file an install would write, and
    /// writes nothing.
    Preview(DeckOptions),
    /// Backs up the existing Decker config byte-for-byte and writes the starter
    /// profile.
    Install(DeckOptions),
    /// Restores the backup only while the live config still matches what was
    /// installed; an edited config is kept and reported as a conflict.
    Uninstall { config: Option<PathBuf> },
}

/// Where the starter profile goes and what its button runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckOptions {
    /// The Decker config file to write; absent, the platform's own.
    pub config: Option<PathBuf>,
    /// The Spaceport executable the button runs; absent, this executable.
    pub app: Option<PathBuf>,
}

pub(super) const DECK_USAGE: &str = "\
spaceport deck preview [--config PATH] [--app PATH] [--window ID]
    Print the Decker starter profile this would install and every file the
    install would write or replace, and write nothing. --config picks the
    Decker config file (default: Decker's own path for this platform, on
    macOS ~/Library/Application Support/decker/config.toml). --app picks the
    Spaceport executable the profile's button runs (default: this one), and
    --window picks the Spaceport window the Overview button opens (default:
    the active window `window list` reports, or the only one).
spaceport deck install [--config PATH] [--app PATH] [--window ID]
    Write the starter profile: one Decker page whose Overview button runs
    the Spaceport executable at its absolute path with explicit argv
    (`window focus ID`, then `ui panel overview --window ID`). An existing
    Decker config is kept byte-for-byte beside it as
    <config>.spaceport-backup, and what was installed is recorded in
    <config>.spaceport-installed.json. Refuses (exit 1) when a profile is
    already recorded there, when --app is missing or its `ui --help` has no
    panel command, or when several windows are open and none active.
spaceport deck uninstall [--config PATH]
    Restore the kept config byte-for-byte, or remove the installed config
    when there was none before, only while the live config still matches
    what install wrote. A config edited or deleted since install is kept as
    it is, and the conflict is reported (exit 1) with the backup's path.
    Nothing else changes: Decker, terminals and agents keep running, and no
    Spaceport setting is touched.";

pub(super) fn deck(args: &mut Args) -> Result<DeckCommand, CliError> {
    let Some(verb) = args.verb() else {
        return Err(CliError::MissingArgument {
            command: "deck",
            what: "preview, install, or uninstall",
        });
    };
    let config = args.option("--config")?.map(PathBuf::from);
    let app = args.option("--app")?.map(PathBuf::from);
    Ok(match verb.to_str() {
        Some("preview") => DeckCommand::Preview(DeckOptions { config, app }),
        Some("install") => DeckCommand::Install(DeckOptions { config, app }),
        Some("uninstall") => DeckCommand::Uninstall { config },
        _ => return Err(unknown("deck", verb)),
    })
}
