//! The optional mark beside an agent's idle age, independent of whether ages show.
use serde::Deserialize;

/// Declare the config spelling and the picker's message together, in menu order.
macro_rules! idle_icons {
    ($($(#[$attr:meta])* $variant:ident => $name:literal, $label:literal;)+) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum AgentIdleIcon {
            $($(#[$attr])* $variant,)+
        }

        // A derived enum also accepts a TOML table like `{ moon = {} }`.
        impl<'de> Deserialize<'de> for AgentIdleIcon {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let name = String::deserialize(deserializer)?;
                match name.as_str() {
                    $($name => Ok(Self::$variant),)+
                    other => Err(serde::de::Error::unknown_variant(other, &[$($name,)+])),
                }
            }
        }

        impl AgentIdleIcon {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }

            pub const fn message(self) -> &'static str {
                match self {
                    $(Self::$variant => $label,)+
                }
            }
        }
    };
}

idle_icons! {
    #[default]
    Moon => "moon", "settings-sidebar-idle-icon-moon";
    Clock => "clock", "settings-sidebar-idle-icon-clock";
    Zzz => "zzz", "settings-sidebar-idle-icon-zzz";
    HollowRing => "hollow-ring", "settings-sidebar-idle-icon-hollow-ring";
    Hourglass => "hourglass", "settings-sidebar-idle-icon-hourglass";
    Coffee => "coffee", "settings-sidebar-idle-icon-coffee";
    SleepingFrog => "sleeping-frog", "settings-sidebar-idle-icon-sleeping-frog";
    /// Keep the age without a mark.
    None => "none", "settings-sidebar-idle-icon-none";
    SleepingWizard => "sleeping-wizard", "settings-sidebar-idle-icon-sleeping-wizard";
    CrystalBall => "crystal-ball", "settings-sidebar-idle-icon-crystal-ball";
    Ghost => "ghost", "settings-sidebar-idle-icon-ghost";
    Bat => "bat", "settings-sidebar-idle-icon-bat";
    Candle => "candle", "settings-sidebar-idle-icon-candle";
    BlackCat => "black-cat", "settings-sidebar-idle-icon-black-cat";
    Cobweb => "cobweb", "settings-sidebar-idle-icon-cobweb";
    Potion => "potion", "settings-sidebar-idle-icon-potion";
    Tombstone => "tombstone", "settings-sidebar-idle-icon-tombstone";
}
