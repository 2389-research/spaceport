// ABOUTME: Defines build identity and fixed window presentation values.
// ABOUTME: Keeps development and signed macOS metadata tied to their build inputs.
//! Values fixed at build time or by the reference design: the app identity
//! the OS sees, the build channel, the tab strip's geometry, and the version.

// Every window carries the product name; the focused space follows it.
pub(crate) const WINDOW_TITLE: &str = spaceport_client::APP_NAME;

/// The external runtime that owns daemon announcements and release notes.
pub(crate) const HERDR_NAME: &str = "Herdr"; // i18n: data

// Development has its own identity. The preview and production channels share
// `ai.2389.spaceport`, so the compiled channel selects the Sparkle feed.
pub(crate) const APP_ID: &str = env!("SPACEPORT_APP_ID");
// Keep the inherited release route closed until Spaceport's identity is configured.
const _: () = assert!(
    option_env!("HERDR_RELEASE_VERSION").is_none(),
    "Spaceport release identity is not configured"
);

/// What kind of build this is, decided once by the build script's
/// `preview_identity::select`. Code that behaves differently in a release build
/// asks this, never the app ID or version strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Channel {
    /// An ordinary local or worktree build.
    Development,
    /// The signed macOS preview route.
    MacosPreview,
    /// The production channel: the stable macOS Sparkle feed, and the Linux
    /// packages, which update through their distribution's own tooling.
    Production,
}

impl Channel {
    /// The name the build script compiles in, and the key `sparkle.json` files
    /// each signed channel's feed under.
    #[cfg_attr(
        not(all(target_os = "macos", feature = "macos-updater")),
        allow(
            dead_code,
            reason = "only the native updater files feeds by channel so far"
        )
    )]
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::MacosPreview => "macos-preview",
            Self::Production => "production",
        }
    }

    /// The channel the build script names, or `None` for any other text.
    pub(crate) const fn parse(name: &str) -> Option<Self> {
        match name.as_bytes() {
            b"development" => Some(Self::Development),
            b"macos-preview" => Some(Self::MacosPreview),
            b"production" => Some(Self::Production),
            _ => None,
        }
    }
}

// An unknown channel stops the build: there is no runtime fallback.
#[cfg_attr(
    not(all(target_os = "macos", feature = "macos-updater")),
    allow(dead_code, reason = "only the native updater reads the channel so far")
)]
pub(crate) const CHANNEL: Channel = match Channel::parse(env!("SPACEPORT_BUILD_CHANNEL")) {
    Some(channel) => channel,
    None => panic!("SPACEPORT_BUILD_CHANNEL is not a known build channel"),
};

/// Signed releases carry an explicit version; ordinary local builds say dev.
pub(crate) const APP_VERSION: &str = env!("SPACEPORT_APP_VERSION");

// Wayland app ID and X11 WM_CLASS, from the same compiled identity: Linux
// packages carry the release ID and an ordinary build carries the development
// one.
pub(crate) const LINUX_APP_ID: &str = APP_ID;

// Even tab cells, as on herdr.dev, so short labels do not collapse to a sliver.
pub(crate) const TAB_WIDTH: f32 = 64.;
// The reference strip is a shallow band: chrome, not a toolbar.
pub(crate) const TAB_HEIGHT: f32 = 24.;

// The git commit hash embedded by build.rs for source/dev builds.
pub(crate) const BUILD_COMMIT: Option<&str> = option_env!("HERDR_BUILD_COMMIT");

#[cfg(test)]
mod tests;
