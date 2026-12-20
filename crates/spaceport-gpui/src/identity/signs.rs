// ABOUTME: The 24 published sign paths, indexed by the sign the allocator assigns.
// ABOUTME: Data only: each entry is even-odd SVG path data in a 32-unit view box (PRD §26).

//! §26 indexes the 24 even-odd SVG paths directly by `sign`, which the
//! allocator sets to `slot mod 24`, so this table *is* that index: its order is
//! the contract, it is not sorted, and an entry is never re-ordered, re-wound or
//! replaced without a new design revision. The even-odd fill rule is what keeps
//! Orbit's hole and Stack's split open, and no path here carries a stroke, a
//! gradient or a transform.
//!
//! [`Outline::parse`](super::outline::Outline::parse) reads the data; nothing
//! here reads a file, because the painter runs on the UI thread.

/// One published sign.
pub(crate) struct Sign {
    /// The atlas's name for the shape, which the QA-20 artwork row names too.
    pub(crate) name: &'static str,
    /// Even-odd SVG path data in the 32-unit view box.
    pub(crate) path: &'static str,
}

/// The 24 signs, at the index `sign` a slot assigns (PRD §26). Not sorted: the
/// position is the sign.
pub(crate) const SIGNS: [Sign; 24] = [
    Sign {
        name: "Bolt",
        path: "M18 1H29L18 13H28L7 32L13 19H3Z",
    },
    Sign {
        name: "Orbit",
        path: "M16 1A15 15 0 1 1 15.99 1M16 8A8 8 0 1 0 16.01 8M16 13A3 3 0 1 1 15.99 13",
    },
    Sign {
        name: "Stack",
        path: "M1 10L16 2L31 10L16 18ZM2 16L16 23L30 16V23L16 30L2 23Z",
    },
    Sign {
        name: "Spark",
        path: "M16 0L20.5 11.5L32 16L20.5 20.5L16 32L11.5 20.5L0 16L11.5 11.5Z",
    },
    Sign {
        name: "Bloom",
        path: "M16 13C-1 -13 -13 19 12 16C-12 23 6 43 16 19C22 43 45 22 20 16C45 15 26 -13 16 13Z",
    },
    Sign {
        name: "Peak",
        path: "M0 29L14 3H19L32 29H23L16 15L9 29Z",
    },
    Sign {
        name: "Plus",
        path: "M11 1H21V11H31V21H21V31H11V21H1V11H11Z",
    },
    Sign {
        name: "Crescent",
        path: "M24 2A15 15 0 1 0 30 22A13 13 0 0 1 24 2Z",
    },
    Sign {
        name: "Crown",
        path: "M1 7L10 15L16 3L22 15L31 7L27 28H5Z",
    },
    Sign {
        name: "Slalom",
        path: "M2 1L15 16L2 31H12L25 16L12 1ZM23 1H31V9H23Z",
    },
    Sign {
        name: "Beacon",
        path: "M1 16Q16 -6 31 16Q16 38 1 16M16 9A7 7 0 1 0 16.01 9M16 13A3 3 0 1 0 16.01 13",
    },
    Sign {
        name: "Switch",
        path: "M3 4H29V11H3ZM3 21H29V28H3Z",
    },
    Sign {
        name: "Kite",
        path: "M16 0L32 16L16 32L0 16ZM16 10L10 16L16 22L22 16Z",
    },
    Sign {
        name: "Cross",
        path: "M1 7L7 1L16 10L25 1L31 7L22 16L31 25L25 31L16 22L7 31L1 25L10 16Z",
    },
    Sign {
        name: "Anchor",
        path: "M12 2H20V20L30 12V22L16 31L2 22V12L12 20Z",
    },
    Sign {
        name: "Paw",
        path: "M7 24Q16 3 25 24Q28 33 16 29Q4 33 7 24M2 6H9V15H2ZM12 1H20V11H12ZM23 6H30V15H23Z",
    },
    Sign {
        name: "Gate",
        path: "M2 30V15A14 14 0 0 1 30 15V30H21V15A5 5 0 0 0 11 15V30Z",
    },
    Sign {
        name: "Flag",
        path: "M3 1H10V31H3ZM13 2L32 11L13 19Z",
    },
    Sign {
        name: "Treads",
        path: "M1 29L9 3H17L9 29ZM15 29L23 3H31L23 29Z",
    },
    Sign {
        name: "Cube",
        path: "M16 0L30 8V24L16 32L2 24V8ZM16 15L5 9V21L16 27Z",
    },
    Sign {
        name: "Wave",
        path: "M1 12Q8 2 16 10T31 9V20Q24 30 16 22T1 23Z",
    },
    Sign {
        name: "Shard",
        path: "M2 2H30L16 31Z",
    },
    Sign {
        name: "Rotor",
        path: "M16 16L2 11L8 1L16 16L21 2L31 8L16 16L30 21L24 31L16 16L11 30L1 24Z",
    },
    Sign {
        name: "Portal",
        path: "M2 2H30V30H2ZM10 10V22H22V10Z",
    },
];

/// The sign numbered `sign`, or `None` past the last one.
pub(crate) fn sign(sign: u8) -> Option<&'static Sign> {
    SIGNS.get(usize::from(sign))
}
