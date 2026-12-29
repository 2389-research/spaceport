//! `[session_identity]`: whether a session's identity badge is drawn, which
//! treatment it shows, and the size, colour and motion it uses.
//!
//! Show identity ships off for every install, existing and fresh, and nothing
//! here turns it on: only a person reaching Settings → Appearance → Session
//! identity can, and reading this table changes nothing they did not write.
//! Each key is read on its own, so a value this build cannot use falls back to
//! its documented default instead of taking the rest of the table with it, and
//! a load never rewrites the file, so a value a newer build wrote stays as it
//! is until a person changes it.

use crate::config::ParseMode;
use crate::parse_hex;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

mod error;
pub use error::Error;

/// The six controls of Settings → Appearance → Session identity: whether the
/// badge shows, and how it draws. Off, at the expanded size, in full colour
/// from the theme's accent, following the system's motion setting, until a
/// person changes one (PRD PF-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionIdentity {
    /// `color_mode`: whether the treatment carries its own dye, neutral values
    /// alone, or one tinted hue (PRD §15, VS-06).
    pub color_mode: ColorMode,
    /// `enabled`: whether a pane draws the badge. Off for every install,
    /// existing and fresh; nothing in the app turns it on.
    pub enabled: bool,
    /// `motion`: whether the badge follows the system's reduced-motion
    /// preference or always draws still.
    pub motion: Motion,
    /// `starting_size`: the size a window first draws the badge at, which the
    /// fit ladder then lowers to the room the pane has.
    pub starting_size: StartingSize,
    /// `tint`: where a tinted treatment's hue comes from.
    pub tint: Tint,
    /// `treatment`: which of the 75 stable treatments the badge draws; 01
    /// Callsign and 02 Waybill are drawn, and anything else shows Callsign.
    pub treatment: Treatment,
}

impl Default for SessionIdentity {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::Full,
            enabled: false,
            motion: Motion::System,
            starting_size: StartingSize::Expanded,
            tint: Tint::Theme,
            treatment: Treatment::CALLSIGN,
        }
    }
}

/// How a treatment is coloured: the session's own dye, neutral values alone,
/// or a single hue mapped from black through its middle value to white (VS-06).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    /// The treatment's own dye, recognisable across the room.
    #[default]
    Full,
    /// Neutral values only, so shape survives the removal of hue.
    Monochrome,
    /// One hue, the theme's or a custom one, mapped from black through its
    /// middle value to white.
    Tinted,
}

/// Whether the badge animates: it follows the system's reduced-motion
/// preference, or draws still whatever the system asks.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    /// Follow the system's reduced-motion preference.
    #[default]
    System,
    /// Draw still, ignoring what the system prefers.
    Still,
}

/// How large a window first draws the badge: the expanded one, or the folded
/// tab. Either way the fit ladder lowers it to the room the pane has.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StartingSize {
    /// The full badge, as large as the pane allows.
    #[default]
    Expanded,
    /// The folded tab.
    Tab,
}

/// Where a tinted treatment's hue comes from: the theme's accent, or a colour
/// of the person's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tint {
    /// The theme's accent, which is what a config that never names a tint
    /// draws, and what a tint this build cannot read falls back to.
    #[default]
    Theme,
    /// A custom sRGB colour, as packed `0xRRGGBB`.
    Custom(u32),
}

impl Tint {
    /// The config spelling, `"theme"` or `#rgb`/`#rrggbb`, which serializing
    /// writes and deserializing reads back.
    fn spelling(self) -> String {
        match self {
            Self::Theme => "theme".to_owned(),
            Self::Custom(color) => format!("#{color:06x}"),
        }
    }
}

impl Serialize for Tint {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.spelling())
    }
}

impl<'de> Deserialize<'de> for Tint {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        match text.as_str() {
            "theme" => Ok(Self::Theme),
            colour => parse_hex(colour).map(Self::Custom).ok_or_else(|| {
                <D::Error as serde::de::Error>::custom("a tint is \"theme\" or a hex colour")
            }),
        }
    }
}

/// One of the 75 stable treatment IDs (PRD §25). This build draws 01 Callsign
/// and 02 Waybill; any other treatment it can name falls back to Callsign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Treatment(u8);

impl Treatment {
    /// Callsign, treatment 01: the style a config shows until a person picks
    /// another, and the fallback for an ID this build does not draw.
    pub const CALLSIGN: Self = Self(1);
    /// The lowest and highest treatment IDs this build draws.
    pub const MIN: u8 = 1;
    pub const MAX: u8 = 75;

    /// `id` as a treatment, when this build draws that one.
    pub const fn new(id: u8) -> Option<Self> {
        if id >= Self::MIN && id <= Self::MAX {
            Some(Self(id))
        } else {
            None
        }
    }

    /// The stable treatment ID, which the file names.
    pub const fn id(self) -> u8 {
        self.0
    }
}

impl Default for Treatment {
    fn default() -> Self {
        Self::CALLSIGN
    }
}

impl<'de> Deserialize<'de> for Treatment {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = u8::deserialize(deserializer)?;
        Self::new(id)
            .ok_or_else(|| <D::Error as serde::de::Error>::custom("a treatment ID is 1 to 75"))
    }
}

/// The raw `[session_identity]` table. Every key is kept as written, so one
/// value this build cannot read never takes the others with it.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct SessionIdentitySettings {
    color_mode: Option<toml::Value>,
    enabled: Option<toml::Value>,
    motion: Option<toml::Value>,
    starting_size: Option<toml::Value>,
    tint: Option<toml::Value>,
    treatment: Option<toml::Value>,
}

impl SessionIdentitySettings {
    /// The table as the app uses it. On load a value this build cannot read
    /// falls back to its documented default; an edit is refused instead, so
    /// the settings writer never stores a value the app would silently
    /// replace.
    pub(crate) fn resolve(&self, mode: ParseMode) -> crate::Result<SessionIdentity> {
        Ok(SessionIdentity {
            color_mode: read_key(&self.color_mode, mode, Error::ColorMode)?,
            // A missing `enabled` is the shipped default: off.
            enabled: read_key(&self.enabled, mode, Error::Enabled)?,
            motion: read_key(&self.motion, mode, Error::Motion)?,
            starting_size: read_key(&self.starting_size, mode, Error::StartingSize)?,
            tint: read_key(&self.tint, mode, Error::Tint)?,
            treatment: read_key(&self.treatment, mode, Error::Treatment)?,
        })
    }
}

/// One key's value in `T`'s own spelling, or `T::default()` when the key is
/// absent or, on load, unreadable; `refused` names the key an edit refused.
fn read_key<T: Default + DeserializeOwned>(
    value: &Option<toml::Value>,
    mode: ParseMode,
    refused: fn(String) -> Error,
) -> crate::Result<T> {
    let Some(value) = value else {
        return Ok(T::default());
    };
    match serde_json::from_value::<T>(serde_json::to_value(value)?) {
        Ok(value) => Ok(value),
        Err(_) if matches!(mode, ParseMode::Load) => Ok(T::default()),
        Err(_) => Err(refused(value.to_string()).into()),
    }
}
