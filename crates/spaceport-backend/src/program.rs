// ABOUTME: Defines OSC 7501 record identity and state for native terminals and Rex.
// ABOUTME: Keeps private labels and program text out of desktop diagnostics.
use serde::{Deserialize, Serialize};

pub const MAX_RECORDS: usize = 256;
pub const TOKEN: &str = "spaceport_osc7501";

/// Most urgent first. Keep each child for attribution.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Blocked,
    Error,
    Working,
    Done,
    Idle,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Permission,
    Question,
    Auth,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Status {
    pub state: State,
    pub kind: Option<Kind>,
    pub progress: Option<u8>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub state: State,
    pub kind: Option<Kind>,
    pub progress: Option<u8>,
    pub observed_ms: u64,
    pub previous: Option<State>,
}

// OSC 7501 allows an unnamed root and up to eight nonempty ASCII segments.
pub fn valid_record_id(id: &str) -> bool {
    id.is_empty()
        || (id.len() <= 128
            && id.split('/').count() <= 8
            && id.split('/').all(|part| {
                (1..=32).contains(&part.len())
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
            }))
}
