// ABOUTME: Select the identity a build is compiled with: development, macOS preview or production.
// ABOUTME: No build takes a release identity unless its build script asked for one.

/// The channel of an ordinary development build.
pub const DEVELOPMENT: &str = "development";
/// The channel of the signed macOS preview route.
pub const MACOS_PREVIEW: &str = "macos-preview";
/// The channel of a production release: signed for macOS, packaged for Linux.
pub const PRODUCTION: &str = "production";

/// Release channels ship one app identity, so the ID the OS sees never decides
/// which channel a copy follows; the channel does.
const RELEASE_APP_ID: &str = include_str!("macos-preview-app-id");

/// What a build was asked to be: the one identity request its build script read.
#[derive(Debug, PartialEq, Eq)]
pub enum Requested<'a> {
    Development,
    MacosPreview(&'a str),
    Production(&'a str),
}

/// What a build is: its channel name, the app ID the OS sees, and its version.
#[derive(Debug, PartialEq, Eq)]
pub struct Identity<'a> {
    pub channel: &'static str,
    pub app_id: &'static str,
    pub version: &'a str,
}

/// The only place that decides a build's channel and identity.
pub fn select<'a>(requested: Requested<'a>, target_os: &str) -> Option<Identity<'a>> {
    let (channel, version) = match requested {
        Requested::Development => (DEVELOPMENT, None),
        Requested::MacosPreview(version) => (MACOS_PREVIEW, Some(version)),
        Requested::Production(version) => (PRODUCTION, Some(version)),
    };
    let Some(version) = version else {
        return Some(Identity {
            channel,
            app_id: app_id(include_str!("development-app-id"))?,
            version: "dev",
        });
    };
    if !requested.ships_release_identity(target_os) || !release_version(version) {
        return None;
    }
    Some(Identity {
        channel,
        app_id: app_id(RELEASE_APP_ID)?,
        version,
    })
}

impl Requested<'_> {
    /// The targets a release channel builds for. The macOS preview is a signed
    /// app bundle Sparkle updates; the production channel also covers Linux
    /// packages, which update through their distribution's own tooling.
    fn ships_release_identity(&self, target_os: &str) -> bool {
        match self {
            Self::Development => false,
            Self::MacosPreview(_) => target_os == "macos",
            Self::Production(_) => matches!(target_os, "macos" | "linux"),
        }
    }
}

/// A release version, `YYYYMMDD.COUNTER`: every part positive, no leading
/// zeros, nothing around it. The preview and production channels, and the Linux
/// packages built as production, share one version space.
fn release_version(version: &str) -> bool {
    let Some((date, counter)) = version.split_once('.') else {
        return false;
    };
    let positive_digits = |part: &str| {
        !part.starts_with('0') && !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
    };
    date.len() == 8 && positive_digits(date) && positive_digits(counter)
}

/// Identity data files allow a conventional final newline, but no empty segments
/// or characters that could become a second build-script directive.
pub fn app_id(value: &str) -> Option<&str> {
    let value = value.trim();
    (value.contains('.')
        && value.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        }))
    .then_some(value)
}
