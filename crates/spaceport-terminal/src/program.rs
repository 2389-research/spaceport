// ABOUTME: Reads bounded OSC 7501 records without storing messages or terminal titles.
// ABOUTME: Tracks nested programs through clears, prompts and terminal resets.
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use spaceport_backend::program::{Kind, MAX_RECORDS, State, Status, valid_record_id};
use std::collections::VecDeque;

/// Passive observer for a PTY owner that forwards the original bytes itself.
#[derive(Default)]
pub struct Tracker(crate::scan::Scanner);

impl Tracker {
    /// Emit only changes to the most urgent status. Return the number of capability queries.
    pub fn feed(&mut self, bytes: &[u8], mut changed: impl FnMut(Option<Status>)) -> usize {
        let mut last = self.0.programs.attention();
        let mut queries = 0;
        self.0.feed(
            bytes,
            |_| {},
            |programs, query| {
                queries += usize::from(query);
                let next = programs.attention();
                if last != next {
                    changed(next);
                    last = next;
                }
            },
        );
        queries
    }
}

pub const CAPABILITIES: &[u8] =
    b"\x1b]7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth\x1b\\";

#[derive(Debug, Default)]
pub struct Programs {
    records: VecDeque<Record>,
}

#[derive(Debug)]
struct Record {
    id: String,
    app: Option<String>,
    status: Status,
}

impl Programs {
    /// Prefer a blocked child to a busy parent. Break ties by last update.
    pub fn attention(&self) -> Option<Status> {
        self.records
            .iter()
            .rev()
            .map(|r| r.status)
            .min_by_key(|s| s.state)
    }

    pub fn app(&self, mut id: &str) -> Option<&str> {
        if !self.records.iter().any(|r| r.id == id) {
            return None;
        }
        loop {
            if let Some(app) = self
                .records
                .iter()
                .find(|r| r.id == id)
                .and_then(|r| r.app.as_deref())
            {
                return Some(app);
            }
            if id.is_empty() {
                return None;
            }
            id = id.rsplit_once('/').map_or("", |(parent, _)| parent);
        }
    }

    pub(crate) fn reset(&mut self) {
        self.records.clear();
    }

    pub fn finish(&mut self) {
        self.records
            .retain(|r| matches!(r.status.state, State::Done | State::Error));
    }

    /// The scanner has already removed ESC and the terminator.
    pub(crate) fn observe(&mut self, body: &[u8], overhead: usize) -> bool {
        if body == b"]133;A" || body.starts_with(b"]133;A;") {
            self.finish();
        } else if body == b"]7501;?" {
            return true;
        } else if body.len() + overhead <= 4096
            && let Some(pairs) = body.strip_prefix(b"]7501;")
            && let Some(report) = parse(pairs)
        {
            self.apply(report);
        }
        false
    }

    fn apply(&mut self, report: Report<'_>) {
        let id = report.id;
        let Some(status) = report.status else {
            self.records.retain(|r| {
                !id.is_empty()
                    && r.id != id
                    && !r
                        .id
                        .strip_prefix(id)
                        .is_some_and(|tail| tail.starts_with('/'))
            });
            return;
        };
        if let Some(index) = self.records.iter().position(|r| r.id == id) {
            self.records.remove(index);
        } else if self.records.len() == MAX_RECORDS {
            self.records.pop_front();
        }
        self.records.push_back(Record {
            id: id.into(),
            app: report.app.map(str::to_owned),
            status,
        });
    }
}

struct Report<'a> {
    id: &'a str,
    app: Option<&'a str>,
    // Only an explicit clear removes an existing record.
    status: Option<Status>,
}

fn valid_text(value: &str, encoded: usize, decoded: usize) -> bool {
    value.len() <= encoded
        && STANDARD
            .decode(value)
            .or_else(|_| STANDARD_NO_PAD.decode(value))
            .is_ok_and(|bytes| {
                bytes.len() <= decoded
                    && std::str::from_utf8(&bytes)
                        .is_ok_and(|text| !text.chars().any(char::is_control))
            })
}

fn parse(body: &[u8]) -> Option<Report<'_>> {
    let mut id = None;
    let mut app = None;
    let mut state = "";
    let mut kind = None;
    let mut progress = None;
    for pair in body.split(|b| *b == b':') {
        // Never retarget a malformed child report (especially clear) to the root.
        if let Some(eq) = pair.iter().position(|b| *b == b'=')
            && pair[..eq].trim_ascii() == b"id"
        {
            let value = std::str::from_utf8(&pair[eq + 1..]).ok()?.trim_ascii();
            if value.is_empty() || !valid_record_id(value) {
                return None;
            }
            id = Some(value);
            continue;
        }
        let Ok(pair) = std::str::from_utf8(pair) else {
            continue;
        };
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim_ascii(), value.trim_ascii());
        if key.len() > 16 {
            return None;
        }
        if !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.,+/=-".contains(&b))
        {
            continue;
        }
        match key {
            "state" => state = value,
            "progress" => {
                progress = value
                    .parse::<u8>()
                    .ok()
                    .filter(|n| *n <= 100 && !value.starts_with('+'))
            }
            "kind" => {
                kind = match value {
                    "permission" => Some(Kind::Permission),
                    "question" => Some(Kind::Question),
                    "auth" => Some(Kind::Auth),
                    _ => None,
                }
            }
            "app" if value.len() > 32 => return None,
            "app" => {
                app = (!value.is_empty() && !value.contains('/') && valid_record_id(value))
                    .then_some(value)
            }
            "msg" if !valid_text(value, 2732, 2048) => return None,
            "title" if !valid_text(value, 256, 192) => return None,
            _ => {}
        }
    }
    let id = id.unwrap_or_default();
    let state = match state {
        "working" => State::Working,
        "idle" => State::Idle,
        "done" => State::Done,
        "error" => State::Error,
        "blocked" => State::Blocked,
        "clear" => {
            return Some(Report {
                id,
                app,
                status: None,
            });
        }
        _ => return None,
    };
    let status = Some(Status {
        state,
        kind: kind.filter(|_| state == State::Blocked),
        progress: progress.filter(|_| matches!(state, State::Working | State::Blocked)),
    });
    Some(Report { id, app, status })
}
