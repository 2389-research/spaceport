// ABOUTME: The api revision range a Rex server names when it refuses a handshake.
// ABOUTME: Keep only the two bounded numbers: the reason is untrusted text and nothing else survives.
use serde::{Deserialize, Serialize};

/// The most digits one end of a span may have. A revision is a small counter,
/// so a longer run of digits is not one this client will read or print.
const MAX_DIGITS: usize = 4;

/// The closed range of api revisions a server said it speaks, both ends
/// inclusive. Rex names it in the close reason of a hello it cannot serve,
/// such as "no common API revision: server speaks 0 to 30, client needs 31 to
/// 31; update the server". Nothing else of that untrusted text is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    /// The oldest revision the server said it speaks.
    pub low: u32,
    /// The newest revision the server said it speaks.
    pub high: u32,
}

impl Span {
    /// The revisions a refused handshake said the server speaks, or `None`
    /// when its reason names none this client can read. Both numbers are read
    /// on their own and never the words around them, and a range that runs
    /// backwards gives no span rather than one to guess from.
    pub fn from_close_reason(reason: &str) -> Option<Self> {
        let (_, spoken) = reason.split_once("server speaks ")?;
        // Whatever follows the range is the server's own words: nothing past
        // the next separator is read.
        let range = spoken.split([',', ';']).next()?;
        let (low, high) = range.split_once(" to ")?;
        let (low, high) = (number(low)?, number(high)?);
        (low <= high).then_some(Self { low, high })
    }
}

/// One end of a span: digits only, bounded in length, so it cannot overflow
/// and a long run of them reads as no revision at all.
fn number(text: &str) -> Option<u32> {
    if text.is_empty() || text.len() > MAX_DIGITS || !text.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    text.parse().ok()
}
