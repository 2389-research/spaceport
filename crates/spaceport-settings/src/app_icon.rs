//! `app_icon`: the artwork the Dock and the About box show. The shipped
//! nebula saucer is the default; the others are alternates the user picks in
//! Settings, and each build embeds every one of them.
//!
//! A name this build does not know reads as the default, so a config written
//! by a newer build, or a typo, never stops the rest of it loading.

use serde::Deserialize;

/// Declares each icon once: its variant, the config value that selects it,
/// and the two messages that name and describe it, in the order the Settings
/// picker shows them.
macro_rules! app_icons {
    ($($(#[$doc:meta])* $variant:ident => $name:literal, $label:literal, $description:literal;)+) => {
        /// The artwork the app shows outside its windows.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum AppIcon {
            $($(#[$doc])* $variant,)+
        }

        impl AppIcon {
            /// Every icon, the default first.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            /// The config value that selects it.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }

            /// The icon a config value selects, or the default for a value
            /// this build does not know.
            fn from_name(name: &str) -> Self {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|icon| icon.name() == name)
                    .unwrap_or_default()
            }

            /// The message naming it.
            pub const fn message(self) -> &'static str {
                match self {
                    $(Self::$variant => $label,)+
                }
            }

            /// The message saying in one line what it draws.
            pub const fn description(self) -> &'static str {
                match self {
                    $(Self::$variant => $description,)+
                }
            }
        }
    };
}

app_icons! {
    /// The saucer on its nebula tile, which the app bundles ship.
    #[default]
    Default => "default", "settings-app-icons-default", "settings-app-icons-default-description";
    /// A close-up green head under a green glow, on a starfield.
    GreenAlien => "green-alien", "settings-app-icons-green-alien", "settings-app-icons-green-alien-description";
    /// A silver saucer above a green beam, between the stars.
    UfoSaucer => "ufo-saucer", "settings-app-icons-ufo-saucer", "settings-app-icons-ufo-saucer-description";
    /// The rocket in a Santa hat, among snowflakes.
    HolidayWinter => "holiday-winter", "settings-app-icons-holiday-winter", "settings-app-icons-holiday-winter-description";
    /// A lit pumpkin in space, with a ringed planet near it.
    HolidayHalloween => "holiday-halloween", "settings-app-icons-holiday-halloween", "settings-app-icons-holiday-halloween-description";
    /// A cat in a space helmet, against a neon grid.
    AstroCat => "astro-cat", "settings-app-icons-astro-cat", "settings-app-icons-astro-cat-description";
}

impl<'de> Deserialize<'de> for AppIcon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// What the file holds: a name, or anything else, which is ignored.
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Saved {
            Name(String),
            Anything(serde::de::IgnoredAny),
        }

        Ok(match Saved::deserialize(deserializer)? {
            Saved::Name(name) => Self::from_name(&name),
            Saved::Anything(_) => Self::default(),
        })
    }
}
