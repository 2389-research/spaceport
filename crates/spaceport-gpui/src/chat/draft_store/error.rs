// ABOUTME: Names why a saved-drafts file cannot be read or written.
// ABOUTME: Counts, sizes, and byte positions only: never a draft word or a path.
/// Why a chat drafts file cannot be read, or a set of records cannot be
/// written. Nothing here repeats what a record holds, so a failure can be
/// logged as it is.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    // keep-sorted start
    /// Only where the bytes stopped making sense: `serde_json::Error`'s own
    /// words repeat the offending value, which may be a draft's text.
    #[error(
        "The saved chat drafts are not readable at line {line}, column {column}.",
        line = .0.line(),
        column = .0.column()
    )]
    Decode(#[from] serde_json::Error),
    #[error("The saved chat drafts give {count} files to one record, more than the {limit} kept.")]
    Files { count: usize, limit: usize },
    #[error("The saved chat drafts hold {count} records, more than the {limit} kept.")]
    Records { count: usize, limit: usize },
    #[error("The chat drafts came to {bytes} bytes, more than the {limit} kept.")]
    Size { bytes: usize, limit: u64 },
    #[error("The saved chat drafts hold {bytes} bytes of text, more than the {limit} kept.")]
    Text { bytes: usize, limit: usize },
    #[error("The saved chat drafts owe an answer for {count} prompts, more than the {limit} kept.")]
    Unanswered { count: usize, limit: usize },
    #[error("The saved chat drafts are version {found}; this Spaceport reads version {current}.")]
    Version { current: u32, found: u32 },
    // keep-sorted end
}
