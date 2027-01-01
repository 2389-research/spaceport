// ABOUTME: Times each stage of the phone's connection attempts for connection diagnostics.
// ABOUTME: Stage durations come from a monotonic clock; the report holds no credential.

use crate::ssh::SshError;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Arc, Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

/// How many finished attempts the report keeps; older entries are evicted.
const TIMELINE_CAPACITY: usize = 4;
/// Upper bound on concurrent in-flight attempts tracked simultaneously.
const ACTIVE_CAPACITY: usize = 8;
/// Upper bound on standing link causes waiting for a replacement attempt.
const PENDING_CAPACITY: usize = 16;

/// Identifies the attempt a caller may add a stage or an outcome to.
///
/// A roster refresh, a host check and file transfer belong to no recorded
/// attempt, so they carry `None` and cannot disturb a session's attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct AttemptId(u64);

/// Identifies a link so concurrent retained sessions keep isolated causes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LinkId(u64);

impl LinkId {
    #[cfg(test)]
    pub(crate) const DEFAULT: Self = Self(0);

    pub(crate) fn next() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// Identifies one saved endpoint so a replacement connection takes only the
/// standing cause of the link it replaced, never another host's link.
/// Never formatted into any diagnostic report.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct EndpointKey {
    hostname: String,
    port: u16,
    username: String,
    session: String,
    fingerprint: Option<String>,
}

impl EndpointKey {
    pub(crate) fn new(host: &crate::ssh::SshHost, session: &str) -> Self {
        Self {
            hostname: host.hostname.clone(),
            port: host.port,
            username: host.username.clone(),
            session: session.to_owned(),
            fingerprint: host.fingerprint.clone(),
        }
    }
}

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

/// The cause the next attempt takes, with the link and note that named it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PendingCause {
    link: LinkId,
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

/// A bounded window of finished attempts, plus concurrent attempts in progress.
pub(crate) struct ReconnectTimeline {
    clock: Arc<dyn Clock>,
    records: VecDeque<ReconnectRecord>,
    active: BTreeMap<AttemptId, ActiveAttempt>,
    capacity: usize,
    issued: u64,
    /// How many causes were named, which tells one note from another.
    noted: u64,
    /// Standing causes per link, consumed only by a replacement for that link.
    pending: VecDeque<PendingCause>,
    /// Most recent link per endpoint so a replacement takes only its own cause.
    endpoints: VecDeque<(EndpointKey, LinkId)>,
}

impl ReconnectTimeline {
    pub(crate) fn new(capacity: usize, clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            records: VecDeque::new(),
            active: BTreeMap::new(),
            capacity,
            issued: 0,
            noted: 0,
            pending: VecDeque::new(),
            endpoints: VecDeque::new(),
        }
    }

    /// Names why the next attempt started for one link. A cause already
    /// standing for that link is kept and its note handed back, because the
    /// event that made the link suspect is what a reader needs; whatever
    /// noticed it afterwards is its consequence.
    pub(crate) fn note_cause_for(&mut self, link: LinkId, cause: ReconnectCause) -> CauseNote {
        if let Some(pending) = self.pending.iter().find(|pending| pending.link == link) {
            return CauseNote(pending.note);
        }
        while self.pending.len() >= PENDING_CAPACITY {
            self.pending.pop_front();
        }
        self.noted += 1;
        self.pending.push_back(PendingCause {
            link,
            note: self.noted,
            cause,
        });
        CauseNote(self.noted)
    }

    /// Names why the next attempt started on the default link slot.
    #[cfg(test)]
    pub(crate) fn note_cause(&mut self, cause: ReconnectCause) -> CauseNote {
        self.note_cause_for(LinkId::DEFAULT, cause)
    }

    /// Retires a cause whose link answered: nothing is left for it to explain.
    pub(crate) fn withdraw_cause(&mut self, note: CauseNote) {
        self.pending.retain(|pending| pending.note != note.0);
    }

    /// Retires every standing cause and endpoint binding for a closed link.
    pub(crate) fn withdraw_link(&mut self, link: LinkId) {
        self.pending.retain(|pending| pending.link != link);
        self.endpoints.retain(|(_, id)| *id != link);
    }

    /// Records `next` as the current link for `endpoint` and starts an attempt
    /// bound to the link it replaced, if any.
    pub(crate) fn begin_for_endpoint(&mut self, endpoint: EndpointKey, next: LinkId) -> AttemptId {
        let replaced = self
            .endpoints
            .iter()
            .position(|(key, _)| key == &endpoint)
            .and_then(|index| self.endpoints.remove(index))
            .map(|(_, id)| id);
        while self.endpoints.len() >= PENDING_CAPACITY {
            self.endpoints.pop_front();
        }
        self.endpoints.push_back((endpoint, next));
        self.begin(replaced)
    }

    /// Starts an attempt without abandoning concurrent attempts from other sessions.
    /// Only a pending cause recorded for `replaced` is consumed.
    pub(crate) fn begin(&mut self, replaced: Option<LinkId>) -> AttemptId {
        if self.active.len() >= ACTIVE_CAPACITY
            && let Some((&oldest, _)) = self.active.iter().next()
        {
            self.finish(oldest, ReconnectOutcome::Abandoned);
        }
        let trigger = self.taken_trigger(replaced);
        let started = self.clock.now();
        self.issued += 1;
        let id = AttemptId(self.issued);
        self.active.insert(
            id,
            ActiveAttempt {
                trigger,
                started,
                since: Duration::ZERO,
                last: None,
                stages: Vec::new(),
            },
        );
        id
    }

    /// Closes the stage in progress. Every stage before it must already be marked.
    pub(crate) fn mark(&mut self, attempt: Option<AttemptId>, stage: ReconnectStage) {
        let Some(id) = attempt else {
            return;
        };
        let now = self.clock.now();
        let Some(attempt) = self.active.get_mut(&id) else {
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
        let Some(id) = attempt else {
            return;
        };
        if !self.active.contains_key(&id) {
            return;
        }
        self.mark(Some(id), ReconnectStage::FirstSnapshot);
        self.finish(id, ReconnectOutcome::Succeeded);
    }

    /// Records a failure at the stage the attempt is inside. Harmless once the
    /// attempt has a verdict, so a late bridge exit cannot overwrite it.
    pub(crate) fn failed(&mut self, attempt: Option<AttemptId>, reason: ReconnectFailure) {
        let Some(id) = attempt else {
            return;
        };
        let Some(stage) = self.active.get(&id).map(ActiveAttempt::failing) else {
            return;
        };
        let outcome = ReconnectOutcome::Failed { stage, reason };
        self.finish(id, outcome);
    }

    /// Ends an attempt the client dropped on purpose before it reached a
    /// verdict, such as the loser of a race between a fresh handshake and a
    /// retained link. Nothing failed, so nothing is reported as a failure.
    pub(crate) fn discard(&mut self, attempt: Option<AttemptId>) {
        let Some(id) = attempt else {
            return;
        };
        self.finish(id, ReconnectOutcome::Abandoned);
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

    /// A named cause on the replaced link wins over anything the timeline can
    /// infer. A first attempt is the only one that is not a reconnect.
    fn taken_trigger(&mut self, replaced: Option<LinkId>) -> ReconnectTrigger {
        let reported = replaced.and_then(|link| {
            let index = self
                .pending
                .iter()
                .position(|pending| pending.link == link)?;
            self.pending.remove(index).map(|pending| pending.cause)
        });
        match reported {
            Some(cause) => ReconnectTrigger::Reported(cause),
            None if self.records.is_empty() => ReconnectTrigger::InitialConnect,
            None => ReconnectTrigger::TransportError,
        }
    }

    fn finish(&mut self, id: AttemptId, outcome: ReconnectOutcome) {
        let now = self.clock.now();
        let Some(active) = self.active.remove(&id) else {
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

/// Process-wide bounded diagnostic window shared by concurrent retained sessions.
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

#[cfg(test)]
pub(crate) fn begin_attempt(replaced: Option<LinkId>) -> AttemptId {
    timeline().begin(replaced)
}

pub(crate) fn begin_endpoint_attempt(endpoint: EndpointKey, next: LinkId) -> AttemptId {
    timeline().begin_for_endpoint(endpoint, next)
}

pub(crate) fn withdraw_link(link: LinkId) {
    timeline().withdraw_link(link);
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

pub(crate) fn note_cause_for(link: LinkId, cause: ReconnectCause) -> CauseNote {
    timeline().note_cause_for(link, cause)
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
