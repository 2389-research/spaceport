//! The four families the Exo Array's sixteen studies are listed under, four at
//! a time, and the family a style's own index puts it in.

/// How many Exo Array studies a family holds: the sixteen the Exo Array lists
/// are grouped four at a time.
pub(super) const EXO_FAMILY: usize = 4;

/// One of the Exo Array's four families, which its sixteen studies are listed
/// under, four at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Engineering,
    Optics,
    Signals,
    Xenobiology,
}

impl Family {
    /// Every family, in the order the Exo Array lists them.
    pub const ALL: &[Self] = &[
        Self::Optics,
        Self::Xenobiology,
        Self::Signals,
        Self::Engineering,
    ];

    /// The message naming the family.
    pub(super) const fn message(self) -> &'static str {
        match self {
            Self::Engineering => "settings-ambient-family-engineering",
            Self::Optics => "settings-ambient-family-optics",
            Self::Signals => "settings-ambient-family-signals",
            Self::Xenobiology => "settings-ambient-family-xenobiology",
        }
    }
}
