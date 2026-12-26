// ABOUTME: Sample the Rex tabs its windows draw on a separate, authenticated control channel.
// ABOUTME: Discard late replies and keep screen exports out of the roster and CLI.
use super::*;
use crate::rex::{
    Health, Key,
    panes::{Samples, Target},
};
use control::Screens;
use spaceport_backend::resume::{Gap, Report, Resume};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(test)]
mod tests;

/// One batch the app asked for: the panes to sample and, while a window draws
/// a workspace, the resume records of that workspace's terminals.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Batch {
    screens: Option<Target>,
    resume: Option<crate::rex::resume::Target>,
}

impl Batch {
    /// What the device asks for now: the frames its windows draw, and a resume
    /// read unless the report the window holds already answers its target. A
    /// report is not asked for again until Rex names a change or the
    /// workspace's terminals move: nothing here runs on a timer.
    fn of(monitor: &Monitor, cx: &App) -> Self {
        Self {
            screens: monitor.preview_target(cx),
            resume: monitor.resume_target().filter(|target| {
                !monitor
                    .resume
                    .as_ref()
                    .is_some_and(|report| target.answered_by(report))
            }),
        }
    }

    /// Whether the app wants anything read: a device with nothing to sample and
    /// no workspace to read records for asks for no request at all.
    fn wanted(&self) -> bool {
        self.screens.is_some() || self.resume.is_some()
    }
}

/// What one batch answered: the frames it sampled and the resume report it
/// read. A batch answers neither when the selection it was asked for moved on,
/// so a dropped request lands nothing.
struct Answer {
    screens: Option<Samples>,
    resume: Option<Report>,
}

type Export = Result<(Arc<Batch>, Option<Answer>)>;

/// What one batch asks of the read-only channel. The real channel is a Rex
/// control connection that joined no session; the tests answer in its place.
trait Read {
    fn frame(&mut self, key: &Key, revision: u64) -> Result<spaceport_backend::FrameData>;
    fn record(&mut self, session: &str, block: &str) -> Result<Resume>;
}

impl Read for Screens {
    fn frame(&mut self, key: &Key, revision: u64) -> Result<spaceport_backend::FrameData> {
        self.read(&key.0, &key.1, revision)
    }

    fn record(&mut self, session: &str, block: &str) -> Result<Resume> {
        Screens::resume(self, session, block)
    }
}

#[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
fn open(pin: &Path) -> Result<Screens> {
    let dir = pin.parent().ok_or(Error::Untrusted)?;
    if pin.file_name() != Some(std::ffi::OsStr::new("identity.json"))
        || dir.parent() != Some(Path::new("/private/tmp"))
        || !dir
            .file_name()
            .is_some_and(|s| s.as_encoded_bytes().starts_with(b"rxssh."))
    {
        return Err(Error::Untrusted);
    }
    let path = dir.join("forward.sock");
    let meta = fs::symlink_metadata(&path)?;
    use std::os::unix::fs::FileTypeExt;
    if !meta.file_type().is_socket() || meta.uid() != nix::unistd::geteuid().as_raw() {
        return Err(Error::Untrusted);
    }
    let socket = UnixStream::connect(path)?;
    let identity = verified_pin(pin, &socket)?;
    Screens::open(socket, &identity)
}

fn collect(request: &Arc<Batch>, source: &mut impl Read) -> Result<Option<Answer>> {
    let screens = match &request.screens {
        Some(target) => match frames(request, target, source)? {
            Some(samples) => Some(samples),
            None => return Ok(None),
        },
        None => None,
    };
    let resume = match &request.resume {
        Some(target) => match records(request, target, source)? {
            Some(report) => Some(report),
            None => return Ok(None),
        },
        None => None,
    };
    Ok(Some(Answer { screens, resume }))
}

fn frames(
    request: &Arc<Batch>,
    target: &Target,
    source: &mut impl Read,
) -> Result<Option<Samples>> {
    let mut cells = 0;
    let mut samples = Samples {
        health: Some(Health::Live),
        ..Samples::default()
    };
    for (revision, keys) in target.groups() {
        for key in keys {
            // Only the window and worker own this request. A dropped selection cancels the batch.
            if Arc::strong_count(request) == 1 {
                return Ok(None);
            }
            match source.frame(key, *revision) {
                Ok(frame) if cells + frame.cells.len() <= spaceport_backend::MAX_CELLS as usize => {
                    cells += frame.cells.len();
                    // The VT export of an image-only terminal contains just spaces.
                    if frame.cells.iter().all(|cell| cell.symbol.trim().is_empty()) {
                        samples.blank.insert(key.clone());
                    }
                    samples
                        .frames
                        .insert(key.clone(), (*revision, Arc::new(frame)));
                }
                Ok(_) | Err(Error::Truncated | Error::TooLarge) => {
                    samples.unavailable.insert(key.clone(), *revision);
                }
                Err(Error::Control(control::Error::Moving)) => return Ok(None),
                Err(error) => return Err(error),
            }
        }
    }
    Ok(Some(samples))
}

/// Read the resume record of each terminal the workspace names. A server that
/// has no such method answers Unknown for every terminal and nothing else
/// changes: the roster, the frames and the rest of the connection stand.
fn records(
    request: &Arc<Batch>,
    target: &crate::rex::resume::Target,
    source: &mut impl Read,
) -> Result<Option<Report>> {
    let mut terminals = Vec::with_capacity(target.terminals.len());
    let mut unanswered = false;
    for terminal in &target.terminals {
        if Arc::strong_count(request) == 1 {
            return Ok(None);
        }
        let resume = if unanswered {
            Resume::Unknown { gap: Gap::NoMethod }
        } else {
            match source.record(&target.session_id, &terminal.block_id) {
                Ok(resume) => resume,
                Err(Error::Control(control::Error::Unsupported)) => {
                    unanswered = true;
                    Resume::Unknown { gap: Gap::NoMethod }
                }
                // A record this client refused, or a server that refused this
                // one read: the terminal has no state and the connection stands.
                Err(error) if !error.retryable_transport() => Resume::Unknown {
                    gap: Gap::ReadFailed,
                },
                Err(error) => return Err(error),
            }
        };
        terminals.push(spaceport_backend::resume::Terminal {
            block_id: terminal.block_id.to_string(),
            label: Some(terminal.label.clone()),
            resume,
        });
    }
    Ok(Some(Report {
        session_id: target.session_id.to_string(),
        label: target.label.clone(),
        terminals,
    }))
}

fn serve(
    mut client: Screens,
    requests: mpsc::Receiver<Arc<Batch>>,
    results: &SyncSender<Export>,
    changed: Arc<AtomicBool>,
) -> Result<()> {
    loop {
        let batch = match requests.recv_timeout(Duration::from_millis(250)) {
            Ok(batch) => batch,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                client.service()?;
                notice(&mut client, &changed);
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        let result = collect(&batch, &mut client)?;
        notice(&mut client, &changed);
        if results.send(Ok((batch, result))).is_err() {
            break;
        }
    }
    Ok(())
}

/// Tell the window that Rex named a terminal's resume record changing, so it
/// asks for a fresh read. Only the event's arrival is passed on.
fn notice(client: &mut Screens, changed: &AtomicBool) {
    if client.take_resume_changed() {
        changed.store(true, Ordering::Release);
    }
}

#[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
pub(super) fn install(pin: PathBuf, cx: &mut App) {
    match Channel::launch(move || open(&pin)) {
        Ok(channel) => channel.install(None, cx),
        Err(_) => failed(None, cx),
    }
}

pub(super) struct Channel {
    send: SyncSender<Arc<Batch>>,
    receive: mpsc::Receiver<Export>,
    /// Set by the reader thread when Rex named a resume record changing, which
    /// makes the pump ask for a fresh batch on its next turn.
    changed: Arc<AtomicBool>,
    guard: Option<spaceport_rex_client::ssh::Guard>,
}

impl Channel {
    pub(super) fn start(client: Screens) -> Result<Self> {
        Self::launch(move || Ok(client))
    }

    fn launch(connect: impl FnOnce() -> Result<Screens> + Send + 'static) -> Result<Self> {
        let (send, requests) = mpsc::sync_channel(1);
        let (results, receive) = mpsc::sync_channel(1);
        let changed = Arc::new(AtomicBool::new(false));
        let notice = Arc::clone(&changed);
        std::thread::Builder::new()
            .name("rex-screens".into())
            .spawn(move || {
                if let Err(e) =
                    connect().and_then(|client| serve(client, requests, &results, notice))
                {
                    let _ = results.send(Err(e));
                }
            })?;
        Ok(Self {
            send,
            receive,
            changed,
            guard: None,
        })
    }

    fn reopen(target: &str, pin: &control::Pin, ticket: std::sync::Weak<()>) -> Result<Self> {
        let (client, guard) = spaceport_rex_client::device::reopen_screens(target, pin, ticket)?;
        let mut channel = Self::start(client)?;
        channel.guard = Some(guard);
        Ok(channel)
    }

    pub(super) fn install(self, host: Option<String>, cx: &mut App) {
        let device = host.clone();
        let timer = cx.background_executor().clone();
        let task = cx.spawn(async move |cx| {
            use std::hash::{BuildHasher, RandomState};
            let jitter = RandomState::new();
            let owner = Arc::new(());
            let mut stream = Ok(self);
            let mut attempt = 0;
            loop {
                let result = match stream {
                    Ok(channel) => channel.pump(device.as_deref(), &mut attempt, cx).await,
                    Err(error) => Err(error),
                };
                let Err(error) = result else { return };
                let pin = cx.update(|cx| interrupted(device.as_deref(), &error, cx));
                let (Some(target), Some(pin)) = (device.clone(), pin) else {
                    return;
                };
                timer
                    .timer(recovery::delay(attempt, jitter.hash_one(attempt)))
                    .await;
                attempt = attempt.saturating_add(1);
                let ticket = Arc::downgrade(&owner);
                stream = timer
                    .spawn(async move { Self::reopen(&target, &pin, ticket) })
                    .await;
            }
        });
        if let Some(monitor) = Monitor::find_mut(host.as_deref(), cx) {
            monitor.screens.health = Some(Health::Connecting);
            monitor.tasks.push(task);
        }
    }

    async fn pump(
        self,
        device: Option<&str>,
        attempt: &mut u64,
        cx: &mut gpui::AsyncApp,
    ) -> Result<()> {
        let Self {
            send,
            receive,
            changed,
            guard: _guard,
        } = self;
        let mut pending: Option<Arc<Batch>> = None;
        // Frames asked for whose answers have not come back, and ticks the
        // channel has gone without answering while one is outstanding. A
        // target change or a full request queue must not stop the count: the
        // worker still owns an unanswered export either way. A stream that
        // stops answering stops being live at the budget below. A batch that
        // only read resume records holds no frame, so its wait is not the
        // frames going stale.
        let mut outstanding: u32 = 0;
        let mut waiting: u32 = 0;
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            let keep = cx.update(|cx| -> Result<bool> {
                let Some(monitor) = Monitor::find(device, cx) else {
                    return Ok(false);
                };
                if !matches!(monitor.session.health(), Health::Connecting | Health::Live) {
                    return Ok(false);
                }
                // Rex named a resume record changing, so the report the window
                // holds is stale whatever its targets say.
                let changed = changed.swap(false, Ordering::AcqRel);
                if changed && let Some(monitor) = Monitor::find_mut(device, cx) {
                    monitor.resume = None;
                }
                let Some(monitor) = Monitor::find(device, cx) else {
                    return Ok(false);
                };
                let batch = Batch::of(monitor, cx);
                let wanted = batch.wanted().then(|| Arc::new(batch));
                if changed || pending.as_deref() != wanted.as_deref() {
                    pending = None;
                }
                match receive.try_recv() {
                    Ok(export) => {
                        let (requested, result) = export?;
                        *attempt = 0;
                        if requested.screens.is_some() {
                            outstanding = outstanding.saturating_sub(1);
                        }
                        waiting = 0;
                        if pending
                            .as_ref()
                            .is_some_and(|request| Arc::ptr_eq(request, &requested))
                            && let Some(monitor) = Monitor::find_mut(device, cx)
                        {
                            pending = None;
                            match result {
                                Some(answer) => {
                                    if let Some(screens) = answer.screens {
                                        monitor.screens = screens;
                                    }
                                    if let Some(resume) = answer.resume {
                                        monitor.resume = Some(resume);
                                    }
                                }
                                None => {
                                    monitor.screens = Samples {
                                        health: Some(Health::Connecting),
                                        ..Samples::default()
                                    }
                                }
                            }
                        }
                    }
                    Err(TryRecvError::Disconnected) => {
                        failed(device, cx);
                        return Ok(false);
                    }
                    Err(TryRecvError::Empty) => {
                        if outstanding > 0 {
                            waiting = waiting.saturating_add(1);
                            if waiting == crate::rex::budget::SCREEN_STALL_TICKS
                                && let Some(monitor) = Monitor::find_mut(device, cx)
                                && monitor.screens.health == Some(Health::Live)
                            {
                                // The export went unanswered past its budget:
                                // the last complete frame is not live cells
                                // any more until a fresh one lands.
                                monitor.screens.health = Some(Health::Stale);
                            }
                        }
                    }
                }
                if pending.is_none()
                    && let Some(wanted) = wanted
                    && send.try_send(Arc::clone(&wanted)).is_ok()
                {
                    if wanted.screens.is_some() {
                        outstanding = outstanding.saturating_add(1);
                    }
                    pending = Some(wanted);
                }
                Ok(true)
            })?;
            if !keep {
                return Ok(());
            }
        }
    }
}

fn interrupted(device: Option<&str>, error: &Error, cx: &mut App) -> Option<Arc<control::Pin>> {
    let monitor = Monitor::find_mut(device, cx)?;
    if monitor.session.health() != Health::Live
        || device.is_none()
        || !error.retryable_transport()
        || monitor.session.pin().is_none()
    {
        failed(device, cx);
        return None;
    }
    monitor.screens = Samples {
        health: Some(Health::Connecting),
        ..Samples::default()
    };
    monitor.session.identity()
}

fn failed(device: Option<&str>, cx: &mut App) {
    let Some(monitor) = Monitor::find_mut(device, cx) else {
        return;
    };
    // Only the passive exporter failed. Drop its stale cells. The independent
    // roster still verifies destinations and owns the device connection.
    monitor.screens = Samples {
        health: Some(Health::Error),
        ..Samples::default()
    };
}
