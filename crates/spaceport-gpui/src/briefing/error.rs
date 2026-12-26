// ABOUTME: Preserve the cause of local Briefing generation failures.
// ABOUTME: Distinguish missing workspace evidence from an unavailable model.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Terminal read failed")]
    Terminal,
    #[error("No verified replies or task titles yet")]
    NoExcerpt,
    #[error("Apple Intelligence is unavailable")]
    Unavailable,
    #[error("Briefing helper failed")]
    Helper(#[from] std::io::Error),
    #[error("No usable summary")]
    Invalid,
    #[error("Summary timed out")]
    Timeout,
}
