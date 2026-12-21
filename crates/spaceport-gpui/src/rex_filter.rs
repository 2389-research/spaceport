// ABOUTME: Name the filters `rex agents` accepts without the Rex surface.
// ABOUTME: Keep filter fields and state words shared by every platform's CLI.
//! The CLI parses `rex agents --state` and `--target` on every platform, even
//! where the window has no Rex surface. These are the filter values it carries;
//! matching them against a fleet stays with `rex::fleet` on the platforms that
//! can observe one.

/// One `rex agents` filter: text across the rows, one agent state, and one
/// saved device. A field left out keeps everything.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Filter {
    pub(crate) query: Option<String>,
    pub(crate) state: Option<StateFilter>,
    pub(crate) target: Option<String>,
}

/// The agent state a filter names, spelled as the words `rex agents` prints,
/// with `no-report` apart from a reported `unknown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StateFilter {
    Blocked,
    Error,
    Working,
    Done,
    Idle,
    Unknown,
    NoReport,
}

impl StateFilter {
    /// Parse one of the words a row shows, at the boundary.
    pub(crate) fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "blocked" => Self::Blocked,
            "error" => Self::Error,
            "working" => Self::Working,
            "done" => Self::Done,
            "idle" => Self::Idle,
            "unknown" => Self::Unknown,
            "no-report" => Self::NoReport,
            _ => return None,
        })
    }

    /// The word this filter is spelled with. Only the Unix observation
    /// output prints it; the CLI parses the word on every platform.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Blocked => "blocked",
            Self::Error => "error",
            Self::Working => "working",
            Self::Done => "done",
            Self::Idle => "idle",
            Self::Unknown => "unknown",
            Self::NoReport => "no-report",
        }
    }
}
