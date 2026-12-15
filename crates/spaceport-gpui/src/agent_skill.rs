//! The managed skill that tells agents about the app's client commands.
//! After an explicit install, production releases keep the skill current on
//! startup: it names this app's executable, which moves when the app does.
//! Only files carrying the app's marker are rewritten or removed. Setting
//! `[agent_skill] install = "off"` blocks refresh regardless of the saved choice.
// i18n: migrated
use crate::config::SkillInstall;
use crate::constants::{CHANNEL, Channel};
use gpui::{App, Global};
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

const SKILL: &str = include_str!("../../../skills/spaceport/SKILL.md");
/// Marks a skill file this app manages.
const MARKER: &str = "<!-- spaceport-managed-skill v1";
const NAME: &str = "spaceport";
/// Agent configuration directories under the home directory, whose
/// `skills/` subdirectory agents read.
const ROOTS: [&str; 2] = [".claude", ".agents"];

/// A path as one shell word.
fn shell_word(path: &str) -> String {
    if !path.is_empty()
        && path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c))
    {
        path.to_owned()
    } else {
        format!("'{}'", path.replace('\'', r"'\''"))
    }
}

/// The executable agents are told to run: this one. On Windows that is the
/// console program `spaceport.exe`, which a shell waits for, never its
/// windowed launcher. Call it off the UI thread.
pub(crate) fn executable() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// How agents run `executable`. A macOS app bundle puts nothing on `PATH`,
/// so they are told exactly which file to run.
pub(crate) fn command(executable: Option<&Path>) -> String {
    executable
        .and_then(Path::to_str)
        .map_or_else(|| "spaceport".to_owned(), shell_word)
}

/// The skill, naming `executable` in its commands.
pub(crate) fn text(executable: Option<&Path>) -> String {
    if executable.and_then(Path::to_str).is_none() {
        return SKILL.to_owned();
    }
    text_naming(&command(executable))
}

/// The skill, naming `command` in its commands, as one shell word.
pub(crate) fn text_naming(command: &str) -> String {
    // Every command line in the skill starts with the executable's name.
    substitute_command(SKILL, "spaceport", command)
}

fn substitute_command(text: &str, name: &str, command: &str) -> String {
    // The installed path may itself end in the command name, so replace once.
    text.split_inclusive(' ')
        .map(|part| {
            if let Some(prefix) = part.strip_suffix(&format!("{name} ")) {
                return format!("{prefix}{command} ");
            }
            part.to_owned()
        })
        .collect()
}

fn managed(contents: &str) -> bool {
    contents.contains(MARKER)
}

fn file(root: &Path, name: &str) -> PathBuf {
    root.join("skills").join(name).join("SKILL.md")
}

fn install_error(path: &Path) -> impl FnOnce(std::io::Error) -> crate::Error + '_ {
    move |source| crate::Error::SkillInstall {
        path: path.to_owned(),
        source,
    }
}

/// Writes `text` into each agent directory that exists under `home`.
/// A file the user wrote there under the same name is left alone.
/// Returns where the skill now is. Blocking; run off the UI thread.
pub(crate) fn install(home: &Path, text: &str) -> crate::Result<Vec<PathBuf>> {
    let placed = place(home, NAME, text)?;
    if placed.is_empty() {
        return Err(crate::Error::SkillInstall {
            path: home.join(ROOTS[0]),
            source: std::io::ErrorKind::NotFound.into(),
        });
    }
    Ok(placed)
}

/// Writes one skill into each agent directory that exists under `home`.
fn place(home: &Path, name: &str, text: &str) -> crate::Result<Vec<PathBuf>> {
    let mut placed = Vec::new();
    for root in ROOTS.map(|root| home.join(root)) {
        if !root.is_dir() {
            continue;
        }
        let path = file(&root, name);
        match std::fs::read_to_string(&path) {
            Ok(current) if current == text => {}
            Ok(current) if !managed(&current) => continue,
            Ok(_) => std::fs::write(&path, text).map_err(install_error(&path))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir).map_err(install_error(&path))?;
                }
                std::fs::write(&path, text).map_err(install_error(&path))?;
            }
            Err(error) => return Err(install_error(&path)(error)),
        }
        placed.push(path);
    }
    Ok(placed)
}

/// Removes the skill files this app wrote under `home`, and their folders
/// when nothing else is in them. Blocking; run off the UI thread.
pub(crate) fn remove(home: &Path) -> crate::Result<Vec<PathBuf>> {
    let mut removed = Vec::new();
    for root in ROOTS.map(|root| home.join(root)) {
        for name in [NAME] {
            let path = file(&root, name);
            let Ok(current) = std::fs::read_to_string(&path) else {
                continue;
            };
            if !managed(&current) {
                continue;
            }
            std::fs::remove_file(&path).map_err(install_error(&path))?;
            if let Some(dir) = path.parent() {
                // Only succeeds when the folder is empty, which is the intent.
                let _ = std::fs::remove_dir(dir);
            }
            removed.push(path);
        }
    }
    Ok(removed)
}

/// What the user chose when asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Choice {
    Installed,
    Declined,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    choice: Choice,
}

/// The app's answer about the skill, and whether to ask for one.
#[derive(Default)]
pub(crate) struct AgentSkill {
    choice: Option<Choice>,
    /// Asked at most once per run, by the first window ready to.
    ask: bool,
    /// What the settings allow; unknown until they load, so nothing is
    /// offered or refreshed against a setting not yet read.
    install: Option<SkillInstall>,
    path: Option<PathBuf>,
    /// Rewrite the installed skill once the settings allow it.
    refresh: bool,
}

impl Global for AgentSkill {}

impl AgentSkill {
    fn path() -> Option<PathBuf> {
        crate::preferences::state_dir().map(|dir| dir.join("agent-skill.json"))
    }

    /// Read the saved choice before starting GPUI. Startup never prompts.
    pub(crate) fn load() -> Self {
        Self::load_from(Self::path(), CHANNEL, cfg!(debug_assertions))
    }

    fn load_from(path: Option<PathBuf>, channel: Channel, debug: bool) -> Self {
        let choice = path
            .as_deref()
            .and_then(|path| match spaceport_state_file::read(path, 4096) {
                Ok(bytes) => bytes,
                Err(error) => {
                    tracing::warn!(%error, "Cannot read the agent skill choice");
                    None
                }
            })
            .and_then(|bytes| serde_json::from_slice::<Saved>(&bytes).ok())
            .map(|saved| saved.choice);
        Self {
            choice,
            ask: false,
            install: None,
            path,
            // Preview signing does not grant automatic skill refresh.
            refresh: !debug && channel == Channel::Production && choice == Some(Choice::Installed),
        }
    }

    /// An app that has not been asked yet, saving nowhere.
    #[cfg(test)]
    pub(crate) fn unasked() -> Self {
        Self {
            choice: None,
            ask: true,
            install: Some(SkillInstall::Local),
            path: None,
            refresh: false,
        }
    }

    pub(crate) fn install_global(self, cx: &mut App) {
        // Fixtures never read the user's settings, so they never ask either.
        let follow = self.path.is_some();
        cx.set_global(self);
        if follow {
            crate::config::watch::follow(
                cx,
                // i18n: data
                "agent skill",
                |config| config.agent_skill.install,
                Self::allow,
            )
            .detach();
        }
    }

    /// Applies the settings' `[agent_skill] install`, as loaded or edited.
    fn allow(cx: &mut App, install: SkillInstall) {
        let skill = cx.global_mut::<Self>();
        skill.install = Some(install);
        if install != SkillInstall::Off && std::mem::take(&mut skill.refresh) {
            refresh_installed(cx);
        }
    }

    pub(crate) fn choice(cx: &App) -> Option<Choice> {
        cx.try_global::<Self>().and_then(|skill| skill.choice)
    }

    /// Whether this window should ask now; claims the question so no other
    /// window asks too.
    pub(crate) fn take_ask(cx: &mut App) -> bool {
        let ask = cx.try_global::<Self>().is_some_and(|skill| {
            skill.ask
                && skill
                    .install
                    .is_some_and(|install| install != SkillInstall::Off)
        });
        if ask {
            cx.global_mut::<Self>().ask = false;
        }
        ask
    }

    /// Records the user's answer, saved off the UI thread.
    pub(crate) fn choose(choice: Choice, cx: &mut App) {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::default());
        }
        let skill = cx.global_mut::<Self>();
        skill.choice = Some(choice);
        skill.ask = false;
        // An answer now outdates the start's refresh: installing writes the
        // skill itself, and a removed one must not come back.
        skill.refresh = false;
        let Some(path) = skill.path.clone() else {
            return;
        };
        cx.background_executor()
            .spawn(async move {
                if let Err(error) = spaceport_state_file::write(&path, &Saved { choice }) {
                    tracing::warn!(%error, "Cannot save the agent skill choice");
                }
            })
            .detach();
    }
}

/// Records `choice` as the app records the user's answer, for a process
/// without the app's global, such as the command line. Blocking.
pub(crate) fn save_choice(choice: Choice) -> crate::Result<()> {
    let path = AgentSkill::path().ok_or(crate::Error::MissingStateRoot)?;
    spaceport_state_file::write(&path, &Saved { choice }).map_err(crate::Error::from)
}

/// Rewrites the installed skill if this app's text or location changed.
fn refresh_installed(cx: &mut App) {
    let Ok(home) = crate::config::home() else {
        return;
    };
    cx.background_executor()
        .spawn(async move { refresh(&home) })
        .detach();
}

/// A stale saved choice must not reinstall a removed skill. Refresh each
/// existing copy independently so a read or write error cannot block the rest.
fn refresh(home: &Path) {
    let text = text(executable().as_deref());
    for root in ROOTS {
        let path = file(&home.join(root), NAME);
        if let Err(error) = refresh_copy(&path, &text)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(%error, %root, "Cannot refresh the agent skill");
        }
    }
}

fn refresh_copy(path: &Path, text: &str) -> std::io::Result<()> {
    // Check the marker and update through the same handle, without creating
    // or truncating anything when opening the file.
    let mut copy = std::fs::File::options().read(true).write(true).open(path)?;
    if !copy.metadata()?.is_file() {
        return Ok(());
    }
    let mut current = String::new();
    copy.read_to_string(&mut current)?;
    if managed(&current) && current != text {
        copy.rewind()?;
        copy.write_all(text.as_bytes())?;
        copy.set_len(text.len() as u64)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
