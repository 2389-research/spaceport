//! The app's root `Error`: its own variants from `error.ftl`, and every
//! wrapped error through that error's own mapping.

use super::Localize;
use crate::{Error, i18n::fl};
use std::path::Path;

fn path(path: &Path) -> String {
    path.display().to_string()
}

impl Localize for Error {
    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 133 lines")]
    fn localize(&self) -> String {
        match self {
            // keep-sorted start
            Self::AgentContext { operation, .. } => {
                fl!("error-agent-context", operation = *operation)
            }
            Self::Backdrop(error) => error.localize(),
            Self::Browser(error) => error.localize(),
            Self::BundleExists { path: file } => fl!("error-bundle-exists", path = path(file)),
            Self::BundleWrite { path: file, source } => fl!(
                "error-bundle-write",
                path = path(file),
                error = source.to_string()
            ),
            Self::Caffeine(error) => error.localize(),
            Self::Chat(error) => error.localize(),
            Self::Cleanup {
                source,
                path: file,
                cleanup,
            } => fl!(
                "error-cleanup",
                error = source.to_string(),
                path = path(file),
                cleanup = cleanup.to_string()
            ),
            Self::Client(error) => error.localize(),
            Self::Clipboard(error) => error.localize(),
            // A parser's own diagnostic, which names the line it stopped at.
            Self::ConfigFile { source, .. } => source.to_string(),
            Self::ConfigLoad(error) => error.to_string(),
            Self::ConnectionBusy => fl!("error-connection-busy"),
            Self::ConnectionNotReady => fl!("error-connection-not-ready"),
            Self::Control(error) => error.localize(),
            Self::Daemon(error) => error.localize(),
            Self::Endpoint(error) => error.localize(),
            Self::FileDrop(error) => error.localize(),
            Self::FixtureRead { path: file, source } => fl!(
                "error-fixture-read",
                path = path(file),
                error = source.to_string()
            ),
            Self::FixtureWrite { path: file, source } => fl!(
                "error-fixture-write",
                path = path(file),
                error = source.to_string()
            ),
            Self::Identity(error) => error.localize(),
            Self::ImageAnimationResize => fl!("error-image-animation-resize"),
            Self::ImageDecode(_) => fl!("error-image-decode"),
            Self::ImageDecodeLimit => fl!("error-image-decode-limit"),
            Self::ImageEncode(_) => fl!("error-image-encode"),
            Self::ImageFile { operation, .. } => fl!("error-image-file", operation = *operation),
            Self::ImageFileType => fl!("error-image-file-type"),
            Self::ImageFormat => fl!("error-image-format"),
            Self::ImageInputTooLarge { limit } => {
                fl!("error-image-input-too-large", limit = *limit)
            }
            Self::ImageReadTimeout => fl!("error-image-read-timeout"),
            Self::ImageSize => fl!("error-image-size"),
            Self::ImageTooLarge { limit } => fl!("error-image-too-large", limit = *limit),
            Self::InvalidExternalUrl => fl!("error-invalid-external-url"),
            Self::InvalidSidebarWidth => fl!("error-invalid-sidebar-width"),
            Self::InvalidWindowState => fl!("error-invalid-window-state"),
            Self::InvalidWorktreeNotes => fl!("error-invalid-worktree-notes"),
            // The system's own words, as `Json`, `Toml`, and `TomlEdit` are
            // their parser's.
            Self::Io(error) => error.to_string(),
            Self::Json(error) => error.to_string(),
            Self::Keymap(error) => error.to_string(),
            #[cfg(any(windows, target_os = "macos"))]
            Self::LaunchAtLogin(error) => error.localize(),
            Self::LinkedFileMissing { path: file } => {
                fl!("error-linked-file-missing", path = path(file))
            }
            Self::LinkOnAnotherHost { host } => {
                fl!("error-link-on-another-host", host = host.as_str())
            }
            Self::ListeningPorts(error) => error.localize(),
            Self::LogRead { path: file, source } => fl!(
                "error-log-read",
                path = path(file),
                error = source.to_string()
            ),
            Self::MalformedLink => fl!("error-malformed-link"),
            Self::Menu(error) => error.localize(),
            Self::MissingHome => fl!("error-missing-home"),
            Self::MissingStateRoot => fl!("error-missing-state-root"),
            Self::NoSnapshot => fl!("error-no-snapshot"),
            Self::NoTab => fl!("error-no-tab"),
            Self::NotConnected => fl!("error-not-connected"),
            Self::NotificationMutes(error) => error.localize(),
            Self::Overview(error) => error.localize(),
            #[cfg(target_os = "macos")]
            Self::PageStack => fl!("error-page-stack"),
            Self::Palette(error) => error.localize(),
            Self::PaneImageDecode(_) => fl!("error-pane-image-decode"),
            Self::PaneImageLimit => fl!("error-pane-image-limit"),
            Self::PaneMove(error) => error.localize(),
            Self::Path { path: file, source } => {
                fl!("error-path", path = path(file), error = source.localize())
            }
            Self::PortForward(error) => error.localize(),
            Self::Processes(error) => error.localize(),
            Self::RelativeConfigRoot => fl!("error-relative-config-root"),
            Self::Remote(error) => error.localize(),
            Self::RemoteAgentTools(source) => {
                fl!("error-remote-agent-tools", error = source.localize())
            }
            // The replay library's own diagnostics, in its own words: they
            // name the fixture field or frame that stopped the replay.
            Self::Replay(error) => error.to_string(),
            Self::Request { method, source } => fl!(
                "error-request",
                method = method.to_string(),
                error = source.localize()
            ),
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            Self::RexAttention(error) => error.localize(),
            // The catalog's own words: they name the device field that was
            // refused, and a command line prints them as they are.
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Self::RexHosts(error) => error.to_string(),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Self::RexPreset(error) => error.localize(),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Self::RexWorkspace(error) => super::rex_workspace::message(error),
            Self::ScreenshotImage => fl!("error-screenshot-image"),
            Self::ScreenshotWrite { path: file, source } => fl!(
                "error-screenshot-write",
                path = path(file),
                error = source.to_string()
            ),
            Self::SelectionOffscreen => fl!("error-selection-offscreen"),
            Self::SelectionSize => fl!("error-selection-size"),
            Self::SelectionStale => fl!("error-selection-stale"),
            Self::Settings(error) => error.localize(),
            Self::SettingsSave(source) => fl!("error-settings-save", error = source.localize()),
            Self::SkillInstall { path: dir, source } => fl!(
                "error-skill-install",
                path = path(dir),
                error = source.to_string()
            ),
            Self::Sound(error) => error.localize(),
            Self::SshHosts(error) => error.localize(),
            Self::StaleCloseTarget => fl!("error-stale-close-target"),
            Self::StaleConnection => fl!("error-stale-connection"),
            Self::StalePane => fl!("error-stale-pane"),
            Self::StaleTab => fl!("error-stale-tab"),
            Self::StaleWorkspace => fl!("error-stale-workspace"),
            Self::StateFile(error) => error.localize(),
            Self::TabLayout(error) => error.localize(),
            Self::Toml(error) => error.to_string(),
            Self::TomlEdit(error) => error.to_string(),
            Self::Tunnel(error) => error.localize(),
            Self::UnsupportedCommand => fl!("error-unsupported-command"),
            Self::Updates(error) => error.localize(),
            Self::WorkspaceDocument(error) => error.to_string(),
            Self::WslDrop(error) => error.localize(),
            // keep-sorted end
        }
    }
}
