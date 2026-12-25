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

// Herdr caps metadata values at 80 characters. The tuple fits even at u64::MAX.
type Token = (State, Option<Kind>, Option<u8>, u64, Option<State>);

impl Evidence {
    pub fn to_token(self) -> serde_json::Result<String> {
        let fields: Token = (
            self.state,
            self.kind,
            self.progress,
            self.observed_ms,
            self.previous,
        );
        serde_json::to_string(&fields)
    }

    pub fn from_tokens(tokens: &[(String, String)]) -> Option<Evidence> {
        let (_, value) = tokens.iter().find(|(key, _)| key == TOKEN)?;
        Self::from_token(value)
    }

    pub fn from_token(value: &str) -> Option<Evidence> {
        if value.len() > 80 {
            return None;
        }
        let (state, kind, progress, observed_ms, previous): Token =
            serde_json::from_str(value).ok()?;
        if state == State::Unknown
            || previous == Some(State::Unknown)
            || observed_ms == 0
            || kind.is_some() && state != State::Blocked
            || progress
                .is_some_and(|n| n > 100 || !matches!(state, State::Working | State::Blocked))
        {
            return None;
        }
        Some(Evidence {
            state,
            kind,
            progress,
            observed_ms,
            previous,
        })
    }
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
