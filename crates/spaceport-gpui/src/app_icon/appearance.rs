//! The icon style macOS 26 draws the Dock in.
//!
//! macOS 26 replaced the one app icon with four styles — Regular, Dark,
//! Tinted, and Clear — each in a light or a dark tone, and records the user's
//! choice in the global defaults under `AppleIconAppearanceTheme`. The system
//! styles the icons it draws from the bundle's compiled Icon Composer
//! catalog; an alternate reaches the Dock as one flat image the app drew, so
//! the app styles that one itself.
//!
//! Everything here is data and string parsing, so the mapping is checked
//! without starting AppKit.

/// The style the Appearance pane offers. Its "Dark" choice is `Regular` in the
/// dark tone: the artwork's own colours, drawn for a dark background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    /// The artwork's own colours.
    Regular,
    /// One silhouette in the system accent, over the plate.
    Tinted,
    /// A lighter silhouette, so the plate reads through it as glass does.
    Clear,
}

/// The tone of the surface a styled icon is drawn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    Light,
    Dark,
}

/// Which style and tone the Dock draws in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Appearance {
    pub(super) style: Style,
    pub(super) tone: Tone,
}

impl Appearance {
    /// What a Mac that records no style draws: the artwork itself.
    pub(super) const REGULAR: Self = Self {
        style: Style::Regular,
        tone: Tone::Light,
    };

    /// The appearance `AppleIconAppearanceTheme` names, the style then the
    /// tone as macOS 26 writes them. `Automatic` is the tone that follows the
    /// Mac's light or dark appearance, `dark` naming which one is on now. A
    /// name this build does not know, and the empty name a Mac without the key
    /// reads as, draws `REGULAR`, so a style added later never costs the artwork.
    pub(super) fn parse(theme: &str, dark: bool) -> Self {
        let automatic = if dark { Tone::Dark } else { Tone::Light };
        let (style, tone) = match theme {
            "RegularLight" => (Style::Regular, Tone::Light), // i18n: data
            "RegularDark" => (Style::Regular, Tone::Dark),   // i18n: data
            "RegularAutomatic" => (Style::Regular, automatic), // i18n: data
            "TintedLight" => (Style::Tinted, Tone::Light),   // i18n: data
            "TintedDark" => (Style::Tinted, Tone::Dark),     // i18n: data
            "TintedAutomatic" => (Style::Tinted, automatic), // i18n: data
            "ClearLight" => (Style::Clear, Tone::Light),     // i18n: data
            "ClearDark" => (Style::Clear, Tone::Dark),       // i18n: data
            "ClearAutomatic" => (Style::Clear, automatic),   // i18n: data
            _ => return Self::REGULAR,
        };
        Self { style, tone }
    }

    /// Whether the appearance redraws the artwork, so a draw can hand the
    /// embedded image to AppKit untouched when it does not: only a light tone
    /// in the Regular style leaves it alone.
    pub(super) fn recolours(self) -> bool {
        self.style != Style::Regular || self.tone == Tone::Dark
    }
}

/// The accent a Tinted or Clear icon is drawn in, from the integer
/// `AppleAccentColor` in the global defaults: -1 graphite, then the six
/// colours the Appearance pane lists in order. The multicolour default — no
/// key — and a value this build does not know read as blue, the accent macOS
/// ships with.
pub(super) fn accent(chosen: Option<i64>) -> [u8; 3] {
    /// The accent macOS 26 ships with.
    const BLUE: [u8; 3] = [0x00, 0x7a, 0xff];
    match chosen {
        Some(-1) => [0x8e, 0x8e, 0x93],
        Some(0) => [0xff, 0x52, 0x57],
        Some(1) => [0xf7, 0x82, 0x1b],
        Some(2) => [0xff, 0xc6, 0x00],
        Some(3) => [0x62, 0xba, 0x46],
        Some(4) => BLUE,
        Some(5) => [0xa5, 0x50, 0xa7],
        Some(6) => [0xf7, 0x4f, 0x9e],
        _ => BLUE,
    }
}
