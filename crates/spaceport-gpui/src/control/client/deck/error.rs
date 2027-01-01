//! `deck`'s refusals: what stops an install or an uninstall, said in a
//! sentence a person reads. Every refusal but an I/O failure is decided before
//! a file is touched, so it leaves every file as it was; an I/O failure mid
//! install puts back what the install had written.
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A Spaceport deck profile is already recorded at this path: uninstalling
    /// it first keeps one backup from being overwritten by the next.
    #[error(
        "{}",
        crate::i18n::fl!(
            "deck-already-installed",
            config = config.display().to_string()
        )
    )]
    AlreadyInstalled { config: PathBuf },
    /// The executable the profile's button would run is not there.
    #[error(
        "{}",
        crate::i18n::fl!("deck-app-missing", app = app.display().to_string())
    )]
    AppMissing { app: PathBuf },
    /// The executable is there but cannot show Overview: its `ui --help` does
    /// not offer the panel command, as an older Spaceport would not.
    #[error(
        "{}",
        crate::i18n::fl!("deck-feature-missing", app = app.display().to_string())
    )]
    FeatureMissing { app: PathBuf },
    /// A file the install or the uninstall needed could not be read or
    /// written, named with what was attempted on it.
    #[error(
        "{}",
        crate::i18n::fl!(
            "deck-io",
            action = action.to_string(),
            path = path.display().to_string(),
            reason = source.to_string()
        )
    )]
    Io {
        action: &'static str,
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// A backup from an install that stopped before writing its record: the
    /// person's original config is still there, and installing again over it
    /// would replace it with the starter profile.
    #[error(
        "{}",
        crate::i18n::fl!(
            "deck-orphan-backup",
            backup = backup.display().to_string(),
            config = config.display().to_string()
        )
    )]
    OrphanBackup { backup: PathBuf, config: PathBuf },
    /// A backup or record destination exists and is not a plain file.
    #[error("{}", crate::i18n::fl!("deck-destination", path = path.display().to_string()))]
    Destination { path: PathBuf },
    /// The home directory is not set, so Decker's own config path is unknown.
    #[error("{}", crate::i18n::fl!("deck-no-home"))]
    NoHome,
    /// No Spaceport deck profile is recorded here, so there is nothing an
    /// uninstall could restore.
    #[error(
        "{}",
        crate::i18n::fl!("deck-not-installed", config = config.display().to_string())
    )]
    NotInstalled { config: PathBuf },
    /// The Spaceport executable said which windows are open and the answer was
    /// not a list of windows: it is not a build this installer can bind to.
    #[error("{}", crate::i18n::fl!("deck-windows-unreadable", app = app.display().to_string()))]
    WindowsUnreadable { app: PathBuf },
    /// Spaceport did not answer which windows are open, so the button cannot
    /// name the one to open: the caller passes `--window ID` instead.
    #[error(
        "{}",
        crate::i18n::fl!("deck-windows-unavailable", app = app.display().to_string())
    )]
    WindowsUnavailable { app: PathBuf },
    /// No Spaceport window is open to bind the button to.
    #[error("{}", crate::i18n::fl!("deck-window-none"))]
    WindowNone,
    /// Several Spaceport windows are open and none is active: `--window ID`
    /// picks the one the deck opens.
    #[error("{}", crate::i18n::fl!("deck-window-many", count = count))]
    WindowMany { count: usize },
}
