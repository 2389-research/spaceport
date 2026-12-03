//! Local socket rules adapted from herdr src/server/socket_paths.rs and
//! src/session.rs (Apache-2.0; see ../../spaceport-protocol/NOTICE.md).
//! Modified: explicit release/dev selection, no server spawning or global state.
use crate::{Error, Result};
use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    sync::OnceLock,
};

static LOGIN_CONFIG_HOME: OnceLock<PathBuf> = OnceLock::new();
static TEST_CONFIG_HOME: OnceLock<PathBuf> = OnceLock::new();

/// Sets, once per process, the `XDG_CONFIG_HOME` of the user's login shell,
/// for a process whose own environment has none. An application opened from
/// Finder or a desktop launcher inherits the session's environment rather
/// than the shell's, while a daemon started from that shell keeps its sockets
/// under the shell's root. Only an absolute path is kept: a relative one
/// would resolve against this process's directory, not the shell's. Returns
/// `false` when it is refused or one was already set, which is kept.
pub fn set_login_config_home(path: PathBuf) -> bool {
    path.is_absolute() && LOGIN_CONFIG_HOME.set(path).is_ok()
}

/// A variable of this process's environment for resolving local paths. An
/// unset `XDG_CONFIG_HOME` falls back to [`set_login_config_home`]'s, so the
/// sockets, and an application's settings beside them, are where the daemon
/// keeps them.
///
/// A test that asks for isolation resolves `XDG_CONFIG_HOME` to a private
/// directory of its own instead: it has no user, and loading settings
/// maintains the managed `config.toml` it reads, so resolving `~/.config`
/// there would rewrite the settings of whoever ran the tests. The isolation
/// is explicit — [`isolate_config_home_for_tests`] — because the
/// `test-support` feature unifies into every target of a crate built beside
/// its tests, bins included, and a GUI launched by a live test must resolve
/// the paths its harness prepared for it.
/// The configuration root a test asked for, created once so the tests in
/// one binary share it rather than racing to replace it.
fn test_config_home() -> &'static Path {
    TEST_CONFIG_HOME.get_or_init(|| {
        tempfile::Builder::new()
            .prefix("spaceport-test-config-")
            .tempdir()
            .map(tempfile::TempDir::keep)
            .unwrap_or_else(|_| {
                env::temp_dir().join(format!("spaceport-test-config-{}", std::process::id()))
            })
    })
}

pub fn local_var(name: &str) -> Option<OsString> {
    // A process that asked for test isolation resolves the private root;
    // everyone else falls through, so production behavior is unchanged.
    if name == "XDG_CONFIG_HOME"
        && let Some(isolated) = TEST_CONFIG_HOME.get()
    {
        return Some(isolated.into());
    }
    with_login_config_home(name, |name| env::var_os(name), LOGIN_CONFIG_HOME.get())
}

/// Points this process's `XDG_CONFIG_HOME` resolution at a private directory
/// of its own, created once so the tests in one binary share it rather than
/// racing to replace it. It is left behind when the binary exits, which a
/// test process has no point to remove it at; naming it afresh each run
/// keeps one run's settings out of the next. A test calls this from its
/// fixture setup; a binary never does, so a GUI a test launches resolves
/// the paths the harness prepared.
///
/// Idempotent: the first call wins, later ones observe it.
pub fn isolate_config_home_for_tests() -> &'static Path {
    test_config_home()
}

fn with_login_config_home(
    name: &str,
    var: impl Fn(&str) -> Option<OsString>,
    login: Option<&PathBuf>,
) -> Option<OsString> {
    var(name).or_else(|| {
        (name == "XDG_CONFIG_HOME")
            .then_some(login)
            .flatten()
            .map(Into::into)
    })
}

/// Upstream's configuration root, before the `herdr`/`herdr-dev` directory.
/// Windows has no XDG layout by default, so upstream falls back to `%APPDATA%`
/// there; matching that order is what makes both ends dial the same endpoint.
fn config_root(var: &impl Fn(&str) -> Option<OsString>) -> PathBuf {
    if let Some(dir) = var("XDG_CONFIG_HOME") {
        return dir.into();
    }
    #[cfg(windows)]
    {
        if let Some(dir) = var("APPDATA") {
            return dir.into();
        }
        if let Some(profile) = var("USERPROFILE") {
            return PathBuf::from(profile).join("AppData").join("Roaming");
        }
    }
    var("HOME")
        .map(|home| PathBuf::from(home).join(".config"))
        .unwrap_or_else(env::temp_dir)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ConnectTarget {
    /// Environment overrides, then HERDR_SESSION in the release config directory.
    #[default]
    Local,
    /// Explicit session bypasses socket overrides; "default" selects the root.
    Session { name: String, development: bool },
    /// Exact client protocol socket, not the JSON API socket.
    Socket(PathBuf),
    /// Noninteractive SSH attachment to an installed remote Herdr (POSIX hosts).
    Ssh { target: String, session: String },
    /// A WSL distribution on this Windows machine, attached through `wsl.exe`
    /// running the same bridge an SSH host runs.
    Wsl { distro: String, session: String },
}

/// Whether a name may become a session directory. Both ends derive the same
/// path from it, so a name that escapes the configuration root is refused.
pub(crate) fn valid_session_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !matches!(name, "." | "..")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn app_dir(development: bool) -> &'static str {
    if development { "herdr-dev" } else { "herdr" }
}

/// The directory a release or development installation keeps its sessions in.
pub(crate) fn config_dir(development: bool) -> PathBuf {
    config_root(&local_var).join(app_dir(development))
}

pub fn session_socket(config_dir: &Path, name: &str) -> Result<PathBuf> {
    if !valid_session_name(name) {
        return Err(Error::InvalidSession);
    }
    Ok(if name == "default" {
        config_dir.to_owned()
    } else {
        config_dir.join("sessions").join(name)
    }
    .join("herdr-client.sock"))
}

impl ConnectTarget {
    /// Whether the daemon runs on another machine or inside a WSL distribution,
    /// so its paths, processes, and files are not
    /// this machine's.
    pub fn is_remote(&self) -> bool {
        matches!(self, Self::Ssh { .. } | Self::Wsl { .. })
    }

    /// The session a remote target attaches to.
    pub fn remote_session(&self) -> Option<&str> {
        match self {
            Self::Ssh { session, .. } | Self::Wsl { session, .. } => Some(session),
            _ => None,
        }
    }

    pub fn socket_path(&self) -> Result<PathBuf> {
        self.socket_path_with(local_var)
    }

    /// Standard session endpoint, ignoring socket overrides (including `Socket`).
    /// This identifies a user-configured local location, not a daemon executable.
    pub fn local_session_socket_path(&self) -> Result<PathBuf> {
        self.local_session_socket_path_with(local_var)
    }

    fn local_session_socket_path_with(
        &self,
        var: impl Fn(&str) -> Option<OsString>,
    ) -> Result<PathBuf> {
        let target = if matches!(self, Self::Socket(_)) {
            &Self::Local
        } else {
            self
        };
        target.socket_path_with(|name| match name {
            "HERDR_SOCKET_PATH" | "HERDR_CLIENT_SOCKET_PATH" => None,
            _ => var(name),
        })
    }

    fn socket_path_with(&self, var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf> {
        if self.is_remote() {
            return Err(Error::NoLocalSocket);
        }
        if let Self::Socket(path) = self {
            return Ok(path.clone());
        }
        if matches!(self, Self::Local) {
            if let Some(path) = var("HERDR_SOCKET_PATH") {
                let path = PathBuf::from(path);
                let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("herdr");
                return Ok(path
                    .parent()
                    .unwrap_or(Path::new(""))
                    .join(format!("{stem}-client.sock")));
            }
            if let Some(path) = var("HERDR_CLIENT_SOCKET_PATH") {
                return Ok(path.into());
            }
        }
        let development = matches!(
            self,
            Self::Session {
                development: true,
                ..
            }
        );
        let base = config_root(&var).join(app_dir(development));
        let name = match self {
            Self::Session { name, .. } => name.clone(),
            // A name that is not UTF-8 is refused: falling back to `default`
            // would attach to a session the user did not name.
            _ => match var("HERDR_SESSION") {
                Some(name) => name.into_string().map_err(|_| Error::SessionNotUtf8)?,
                None => "default".into(),
            },
        };
        session_socket(&base, &name)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
