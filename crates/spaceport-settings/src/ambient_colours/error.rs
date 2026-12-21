//! Why a `[sidebar] ambient_colour_studies` value cannot be used.

/// A `[sidebar] ambient_colour_studies` value this build cannot read. The text
/// is what the person has to change.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("sidebar.ambient_colour_studies names {study:?}, which is not an ambient style")]
    InvalidAmbientColourStudies { study: String },
}
