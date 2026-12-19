//! The About box's stage still: the Dev Kit's capture of scene 01 · Outer
//! Track, which the 1.0 layout shows until the renderer that draws it lands.
//!
//! It is a picture rather than a glyph, but the app serves every embedded image
//! from one asset source, so this is that source's entry for it: the file is
//! embedded at build time and nothing reads it from disk.

/// The still, by the asset path `img` draws it from.
pub const ABOUT_STILL: &str = "about/outer-track-vector-800x450.png";

/// Every still the About box can draw, by asset path.
pub(super) fn assets() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    [(
        ABOUT_STILL,
        include_bytes!("../../../assets/about/outer-track-vector-800x450.png").as_slice(),
    )]
    .into_iter()
}
