//! Why a module is not one of the ten the About box ships.
//!
//! The modules are bundled constants, so every one of these is a defect in a
//! copy rather than something a reader did. They are still values rather than
//! panics: a scene whose module will not decode draws without music.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    /// A cell asks for an effect this player does not implement.
    #[error("effect {effect:X} with parameter {param:02X} is not one this player plays")]
    Effect { effect: u8, param: u8 },
    /// The header's fixed bytes run past the module.
    #[error("the module is {len} bytes, short of its header")]
    Header { len: usize },
    /// A cell names an instrument the module does not carry.
    #[error("instrument {instrument} is not one the module carries")]
    Instrument { instrument: u8 },
    /// The four bytes at 1080 are not the tag the kit's modules carry.
    #[error("the module is not tagged M.K.")]
    Magic,
    /// A periodic instrument repeats from somewhere other than its start, which
    /// this player does not follow.
    #[error("instrument {instrument} repeats from {start} bytes into it")]
    RepeatStart { instrument: usize, start: usize },
    /// A periodic instrument's repeat is longer than the instrument.
    #[error("instrument {instrument} repeats {repeat} bytes of its {size}")]
    RepeatLength {
        instrument: usize,
        repeat: usize,
        size: usize,
    },
    /// An instrument's samples run past the module.
    #[error("instrument {instrument}'s samples end past the module's {len} bytes")]
    SampleRange { instrument: usize, len: usize },
    /// The song length is zero or past the module's order list.
    #[error("a song length of {length} is not 1 to 128 orders")]
    SongLength { length: usize },
    /// The module is not at one tempo of 32 or more, which speed six cannot
    /// follow: a second tempo, another speed, or a parameter MOD reads as one.
    #[error("the module is not at one tempo of 32 or more")]
    Tempo,
    /// The patterns the order list names run past the module.
    #[error("the song's {patterns} patterns run past the module's {len} bytes")]
    Truncated { patterns: usize, len: usize },
    /// A volume, in an instrument or a `C` command, is above the range's top.
    #[error("a volume of {volume} is above 64")]
    Volume { volume: u8 },
}
