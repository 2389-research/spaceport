//! What a font family choice applies to: one role, or all of them at once.
use crate::config::FontFace;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FontTarget {
    All,
    Face(FontFace),
}

impl FontTarget {
    /// The face it sets, or `None` for every face at once.
    pub(crate) fn face(self) -> Option<FontFace> {
        match self {
            Self::All => None,
            Self::Face(face) => Some(face),
        }
    }
}
