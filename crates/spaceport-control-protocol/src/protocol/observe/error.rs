//! Why a request of the observe family is refused before the app walks a
//! window: the three bounds this protocol sets on what a caller may ask.
use super::MAX_OFFSET;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The text names no target this app issues: not one shape, so nothing
    /// would resolve it, and asking every window for it would be a walk spent
    /// on an answer that cannot exist.
    #[error("A target is the hexadecimal text `observe sessions` printed, and this is not one")]
    Target,
    /// The page asks from further into the walk than this protocol bounds.
    #[error("An offset must be at most {}", MAX_OFFSET)]
    Offset,
    /// A page of no rows would still cost a whole walk.
    #[error("A page must ask for at least one row")]
    Limit,
}
