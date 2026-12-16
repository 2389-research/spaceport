// ABOUTME: Times each stage of the phone's connection attempts for connection diagnostics.
// ABOUTME: Stage durations come from a monotonic clock; the report holds no credential.

use crate::ssh::SshError;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError},
    time::{Duration, Instant},
};

/// How many finished attempts the report keeps; older entries are evicted.
const TIMELINE_CAPACITY: usize = 4;

/// Identifies the attempt a caller may add a stage or an outcome to.
///
/// A roster refresh, a host check and file transfer belong to no recorded
/// attempt, so they carry `None` and cannot disturb a session's attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AttemptId(u64);

/// Why the link before an attempt became suspect, as the link itself saw it.
///
/// No attempt can tell a slept process from a transport error, so only a caller
/// that watched the link can name these. One cause stands at a time, and an
/// attempt takes it: a failed probe after a network change reads as the change
/// that made the link suspect, not as the probe that noticed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReconnectCause {
    /// The app came back to the foreground and asked the link to prove itself.
    AppResume,
    /// The phone slept while the app was away, as the two clocks tell it.
    Slept,
    /// The platform reported a different network path.
    NetworkChange,
    /// The link went unanswered: a liveness probe or the resume check.
    KeepaliveExpired,
}

impl ReconnectCause {
    fn label(self) -> &'static str {
        match self {
            Self::AppResume => "app resumed",
            Self::Slept => "slept",
            Self::NetworkChange => "network changed",
            Self::KeepaliveExpired => "keepalive expired",
        }
    }
}

/// Why a connection attempt started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReconnectTrigger {
    /// Nothing earlier in the retained window: the phone's first attempt.
    InitialConnect,
    /// An earlier attempt exists and its transport or bridge ended.
    TransportError,
    /// The link that preceded this attempt reported why it became suspect.
    Reported(ReconnectCause),
}

impl ReconnectTrigger {
    fn label(self) -> &'static str {
        match self {
            Self::InitialConnect => "initial connect",
            Self::TransportError => "transport error",
            Self::Reported(cause) => cause.label(),
        }
    }
}

/// A cause named and not yet taken by an attempt.
///
/// The link that named a cause answers for it: a probe that comes back retires
/// only the note it was proving, so it cannot clear one named since.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CauseNote(u64);

/// The cause the next attempt takes, with the note that named it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PendingCause {
    note: u64,
    cause: ReconnectCause,
}

/// The stages a fresh connection passes, in the order it passes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReconnectStage {
    TcpConnect,
    Handshake,
    Authentication,
    Exec,
    FirstSnapshot,
}

impl ReconnectStage {
    fn label(self) -> &'static str {
        match self {
            Self::TcpConnect => "tcp",
            Self::Handshake => "handshake",
            Self::Authentication => "auth",
            Self::Exec => "exec",
            Self::FirstSnapshot => "first snapshot",
        }
    }

    /// The stage after this one, which is the stage still in progress.
    fn next(self) -> Option<Self> {
        match self {
            Self::TcpConnect => Some(Self::Handshake),
            Self::Handshake => Some(Self::Authentication),
            Self::Authentication => Some(Self::Exec),
            Self::Exec => Some(Self::FirstSnapshot),
            Self::FirstSnapshot => None,
        }
    }
}

/// How an attempt failed, in the report's own words rather than an error's.
///
/// This is a projection, not a copy: an unknown or changed host key reads the
/// same, and a failed enrollment with it. Nothing here can carry a fingerprint,
/// a host name, a user name or a password into the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReconnectFailure {
    HostKey,
    Authentication,
    Timeout,
    Cancelled,
    Transport,
    Command,
    Key,
    Enrollment,
    InvalidHost,
    Bridge,
}

impl ReconnectFailure {
    fn label(self) -> &'static str {
        match self {
            Self::HostKey => "host key refused",
            Self::Authentication => "authentication failed",
            Self::Timeout => "timed out",
            Self::Cancelled => "cancelled",
            Self::Transport => "transport error",
            Self::Command => "command refused",
            Self::Key => "invalid phone key",
            Self::Enrollment => "enrollment failed",
            Self::InvalidHost => "invalid host",
            Self::Bridge => "no first snapshot",
        }
    }
}

impl From<&SshError> for ReconnectFailure {
    fn from(error: &SshError) -> Self {
        match error {
            SshError::UnknownHost { .. } | SshError::ChangedHost { .. } => Self::HostKey,
            SshError::Authentication => Self::Authentication,
            SshError::Timeout => Self::Timeout,
            SshError::Cancelled => Self::Cancelled,
            SshError::Connection => Self::Transport,
            SshError::Channel => Self::Command,
            SshError::Key => Self::Key,
            SshError::Enrollment | SshError::UnverifiedEnrollment => Self::Enrollment,
            SshError::InvalidHost => Self::InvalidHost,
        }
    }
}

/// How an attempt ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReconnectOutcome {
    Succeeded,
    Failed {
        stage: ReconnectStage,
        reason: ReconnectFailure,
    },
    /// The client replaced the attempt before it reached either verdict.
    Abandoned,
}

/// One finished connection attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ReconnectRecord {
    trigger: ReconnectTrigger,
    /// Each completed stage with its own duration.
    stages: Vec<(ReconnectStage, Duration)>,
    outcome: ReconnectOutcome,
    total: Duration,
}

impl ReconnectRecord {
    fn headline(&self) -> String {
        match self.outcome {
            ReconnectOutcome::Succeeded => format!(
                "{}: connected in {}",
                self.trigger.label(),
                millis(self.total)
            ),
            ReconnectOutcome::Failed { stage, reason } => format!(
                "{}: failed at {} after {} ({})",
                self.trigger.label(),
                stage.label(),
                millis(self.total),
                reason.label()
            ),
            ReconnectOutcome::Abandoned => {
                format!("{}: replaced before it reported", self.trigger.label())
            }
        }
    }

    fn stages_line(&self) -> String {
        if self.stages.is_empty() {
            return "no stage completed".into();
        }
        self.stages
            .iter()
            .map(|(stage, duration)| format!("{} {}", stage.label(), millis(*duration)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

struct ActiveAttempt {
    id: AttemptId,
    trigger: ReconnectTrigger,
    /// The clock reading the attempt began at.
    started: Duration,
    /// How long ago the last stage finished, which is where the next one starts.
    since: Duration,
    last: Option<ReconnectStage>,
    stages: Vec<(ReconnectStage, Duration)>,
}

impl ActiveAttempt {
    /// The stage the attempt is inside, named as the stage that failed. A dial
    /// that never connected failed in TCP, not after the first snapshot.
    fn failing(&self) -> ReconnectStage {
        match self.last {
            None => ReconnectStage::TcpConnect,
            Some(stage) => stage.next().unwrap_or(ReconnectStage::FirstSnapshot),
        }
    }
}

/// Monotonic source of stage durations. Tests advance it by hand.
pub(crate) trait Clock: Send + Sync {
    fn now(&self) -> Duration;
}

/// Reads a fixed origin, so a report cannot be moved by a wall-clock jump.
struct Monotonic {
    origin: Instant,
}

impl Monotonic {
    fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Clock for Monotonic {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }
}

/// A bounded window of finished attempts, plus the attempt in progress.
pub(crate) struct ReconnectTimeline {
    clock: Arc<dyn Clock>,
    records: VecDeque<ReconnectRecord>,
    active: Option<ActiveAttempt>,
    capacity: usize,
    issued: u64,
    /// How many causes were named, which tells one note from another.
    noted: u64,
    /// The cause standing for the next attempt, which only that attempt takes.
    pending: Option<PendingCause>,
}

impl ReconnectTimeline {
    pub(crate) fn new(capacity: usize, clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            records: VecDeque::new(),
            active: None,
            capacity,
            issued: 0,
            noted: 0,
            pending: None,
        }
    }

    /// Names why the next attempt started. A cause already standing is kept
    /// and its note handed back, because the event that made the link suspect
    /// is what a reader needs; whatever noticed it afterwards is its consequence.
    pub(crate) fn note_cause(&mut self, cause: ReconnectCause) -> CauseNote {
        if let Some(pending) = self.pending {
            return CauseNote(pending.note);
        }
        self.noted += 1;
        self.pending = Some(PendingCause {
            note: self.noted,
            cause,
        });
        CauseNote(self.noted)
    }

    /// Retires a cause whose link answered: nothing is left for it to explain.
    pub(crate) fn withdraw_cause(&mut self, note: CauseNote) {
        if self.pending.is_some_and(|pending| pending.note == note.0) {
            self.pending = None;
        }
    }

    /// Starts an attempt. A still-active one from an earlier generation is
    /// kept as `Abandoned` rather than silently overwriting its evidence.
    pub(crate) fn begin(&mut self) -> AttemptId {
        self.abandon();
        let trigger = self.taken_trigger();
        let started = self.clock.now();
        self.issued += 1;
        let id = AttemptId(self.issued);
        self.active = Some(ActiveAttempt {
            id,
            trigger,
            started,
            since: Duration::ZERO,
            last: None,
            stages: Vec::new(),
        });
        id
    }

    /// Closes the stage in progress. Every stage before it must already be marked.
    pub(crate) fn mark(&mut self, attempt: Option<AttemptId>, stage: ReconnectStage) {
        if !self.owns(attempt) {
            return;
        }
        let now = self.clock.now();
        let Some(attempt) = self.active.as_mut() else {
            return;
        };
        let ended = now.saturating_sub(attempt.started);
        let duration = ended.saturating_sub(attempt.since);
        attempt.since = ended;
        attempt.last = Some(stage);
        attempt.stages.push((stage, duration));
    }

    /// The first snapshot closes a successful attempt; nothing is left to time.
    pub(crate) fn succeeded(&mut self, attempt: Option<AttemptId>) {
        if !self.owns(attempt) {
            return;
        }
        self.mark(attempt, ReconnectStage::FirstSnapshot);
        self.finish(ReconnectOutcome::Succeeded);
    }

    /// Records a failure at the stage the attempt is inside. Harmless once the
    /// attempt has a verdict, so a late bridge exit cannot overwrite it.
    pub(crate) fn failed(&mut self, attempt: Option<AttemptId>, reason: ReconnectFailure) {
        if !self.owns(attempt) {
            return;
        }
        let Some(attempt) = self.active.as_ref() else {
            return;
        };
        let outcome = ReconnectOutcome::Failed {
            stage: attempt.failing(),
            reason,
        };
        self.finish(outcome);
    }

    /// Ends an attempt the client dropped on purpose before it reached a
    /// verdict, such as the loser of a race between a fresh handshake and a
    /// retained link. Nothing failed, so nothing is reported as a failure.
    pub(crate) fn discard(&mut self, attempt: Option<AttemptId>) {
        if self.owns(attempt) {
            self.abandon();
        }
    }

    /// Ends an attempt that reached neither verdict, such as a retired generation.
    fn abandon(&mut self) {
        self.finish(ReconnectOutcome::Abandoned);
    }

    /// The recent attempts, oldest first. Empty until one finishes.
    pub(crate) fn report(&self) -> String {
        if self.records.is_empty() {
            return String::new();
        }
        let mut lines = vec![format!(
            "Reconnect timeline ({} recent attempt{}, oldest first):",
            self.records.len(),
            if self.records.len() == 1 { "" } else { "s" }
        )];
        for (index, record) in self.records.iter().enumerate() {
            lines.push(format!("{}. {}", index + 1, record.headline()));
            lines.push(format!("   {}", record.stages_line()));
        }
        lines.join("\n")
    }

    /// Only the holder of the active attempt adds to it; every other caller,
    /// including one still holding a superseded attempt, adds nothing.
    fn owns(&self, attempt: Option<AttemptId>) -> bool {
        match (attempt, self.active.as_ref()) {
            (Some(id), Some(active)) => active.id == id,
            _ => false,
        }
    }

    /// A named cause wins over anything the timeline can infer. A first attempt
    /// is the only one that is not a reconnect.
    fn taken_trigger(&mut self) -> ReconnectTrigger {
        match self.pending.take() {
            Some(pending) => ReconnectTrigger::Reported(pending.cause),
            None if self.records.is_empty() => ReconnectTrigger::InitialConnect,
            None => ReconnectTrigger::TransportError,
        }
    }

    fn finish(&mut self, outcome: ReconnectOutcome) {
        let now = self.clock.now();
        let Some(active) = self.active.take() else {
            return;
        };
        let record = ReconnectRecord {
            trigger: active.trigger,
            stages: active.stages,
            outcome,
            total: now.saturating_sub(active.started),
        };
        let capacity = self.capacity.max(1);
        while self.records.len() >= capacity {
            self.records.pop_front();
        }
        self.records.push_back(record);
    }
}

fn millis(duration: Duration) -> String {
    format!("{} ms", duration.as_millis())
}

/// The process keeps one window: a phone holds one session at a time.
fn timeline() -> MutexGuard<'static, ReconnectTimeline> {
    static TIMELINE: OnceLock<Mutex<ReconnectTimeline>> = OnceLock::new();
    TIMELINE
        .get_or_init(|| {
            Mutex::new(ReconnectTimeline::new(
                TIMELINE_CAPACITY,
                Arc::new(Monotonic::new()),
            ))
        })
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn begin_attempt() -> AttemptId {
    timeline().begin()
}

pub(crate) fn stage_complete(attempt: Option<AttemptId>, stage: ReconnectStage) {
    timeline().mark(attempt, stage);
}

pub(crate) fn attempt_succeeded(attempt: Option<AttemptId>) {
    timeline().succeeded(attempt);
}

pub(crate) fn attempt_failed(attempt: Option<AttemptId>, reason: ReconnectFailure) {
    timeline().failed(attempt, reason);
}

pub(crate) fn attempt_failed_with(attempt: Option<AttemptId>, error: &SshError) {
    timeline().failed(attempt, ReconnectFailure::from(error));
}

/// Ends the attempt the client gave up on in favour of another, so a dropped
/// session reads as replaced rather than as a bridge that never sent a snapshot.
pub(crate) fn attempt_discarded(attempt: Option<AttemptId>) {
    timeline().discard(attempt);
}

pub(crate) fn note_cause(cause: ReconnectCause) -> CauseNote {
    timeline().note_cause(cause)
}

pub(crate) fn withdraw_cause(note: CauseNote) {
    timeline().withdraw_cause(note);
}

/// Stage timings of the recent connection attempts, for Copy connection diagnostics.
///
/// Empty until one attempt finishes, and never includes a host, user, key or password.
#[uniffi::export]
pub fn diagnostic_reconnect_timeline() -> String {
    timeline().report()
}
