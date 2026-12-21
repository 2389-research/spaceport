//! `[sidebar] ambient_colour_studies`: the studies that always draw their own
//! two hues, whatever `ambient_colours` asks of the rest.
//!
//! A style draws its own pair when its spelling is listed here or
//! `ambient_colours` is `own`; [`colours_for`] is that one rule, which the
//! sidebar layer and the gallery both ask. A style with no study — `off`, the
//! beacon, the garden and the weather — is accepted in the list and changes
//! nothing: the settings crate sits below the sidebar and reads no study table,
//! so the list keeps every ambient spelling and only the layer decides what a
//! study is.

use crate::Ambient;
use crate::AmbientColours;
use std::slice;

mod error;
pub use error::Error;

/// The studies `[sidebar] ambient_colour_studies` lists, in written order,
/// each named once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AmbientColourStudies(Vec<Ambient>);

impl AmbientColourStudies {
    /// The list `spellings` name, in the order written: a spelling that
    /// repeats keeps its first place, and one this build does not know fails
    /// with the study it named.
    pub fn parse(spellings: impl IntoIterator<Item = String>) -> crate::Result<Self> {
        let mut studies = Vec::new();
        for spelling in spellings {
            let style = Ambient::ALL
                .iter()
                .copied()
                .find(|style| style.as_str() == spelling)
                .ok_or_else(|| Error::InvalidAmbientColourStudies {
                    study: spelling.clone(),
                })?;
            if !studies.contains(&style) {
                studies.push(style);
            }
        }
        Ok(Self(studies))
    }

    /// The list as the config file writes it: each study's [`Ambient::as_str`]
    /// spelling, in written order.
    pub fn as_spellings(&self) -> Vec<&'static str> {
        self.0.iter().map(|style| style.as_str()).collect()
    }

    /// Each listed study, in written order.
    pub fn iter(&self) -> slice::Iter<'_, Ambient> {
        self.0.iter()
    }

    /// Whether `style` is listed.
    pub fn contains(&self, style: Ambient) -> bool {
        self.0.contains(&style)
    }

    /// The list as the studies it names.
    pub fn into_vec(self) -> Vec<Ambient> {
        self.0
    }
}

/// The colours `style` draws in: its own pair when it is listed in `studies`
/// or `colours` is [`AmbientColours::Own`], and the theme's otherwise. The one
/// place the rule lives.
pub fn colours_for(colours: AmbientColours, studies: &[Ambient], style: Ambient) -> AmbientColours {
    if colours == AmbientColours::Own || studies.contains(&style) {
        AmbientColours::Own
    } else {
        AmbientColours::Theme
    }
}

/// Toggles `style` in `studies`: appends it when absent, removes it when
/// present, keeping the written order of the rest.
pub fn toggle(studies: &mut Vec<Ambient>, style: Ambient) {
    match studies.iter().position(|listed| *listed == style) {
        Some(index) => {
            studies.remove(index);
        }
        None => studies.push(style),
    }
}
