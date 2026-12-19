//! What reading the kit's score spec can go wrong.
//!
//! The spec is a file the build compiles in, so a failure here is a defect in
//! the copy rather than something a reader did. It is still a value rather
//! than a panic: the stage draws without its strips rather than not at all.

use thiserror::Error;

#[derive(Debug, Error)]
pub(in crate::about) enum Error {
    /// The file is not the JSON the kit writes.
    #[error("the score spec is not readable")]
    Json(#[from] serde_json::Error),
    /// A period is not one a module is written in.
    #[error("period {period} is not a MOD period")]
    Period { period: u16 },
    /// A track's picker number names no scene.
    #[error("picker {picker} names no scene")]
    Picker { picker: usize },
    /// A track does not carry the rows of one loop.
    #[error("picker {picker} carries {rows} rows")]
    Rows { picker: usize, rows: usize },
    /// The spec does not carry every scene.
    #[error("the score spec carries {tracks} tracks")]
    Tracks { tracks: usize },
}
