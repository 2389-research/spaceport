// ABOUTME: Sample the Rex tabs its windows draw on a separate, authenticated control channel.
// ABOUTME: Discard late replies and keep screen exports out of the roster and CLI.
use super::*;
use crate::rex::{
    Health, Key,
    panes::{Samples, Target},
};
use control::Screens;
use std::sync::Arc;
#[cfg(test)]
mod tests;

type Export = Result<(Arc<Target>, Option<Samples>)>;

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

fn collect(
    request: &Arc<Target>,
    mut read: impl FnMut(&Key, u64) -> Result<spaceport_backend::FrameData>,
) -> Result<Option<Samples>> {
    let mut cells = 0;
    let mut samples = Samples {
        health: Some(Health::Live),
        ..Samples::default()
    };
    for (revision, keys) in request.groups() {
        for key in keys {
            // Only the window and worker own this request. A dropped selection cancels the batch.
            if Arc::strong_count(request) == 1 {
                return Ok(None);
            }
            match read(key, *revision) {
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

fn sample(
    mut client: Screens,
    requests: mpsc::Receiver<Arc<Target>>,
    results: &SyncSender<Export>,
) -> Result<()> {
    loop {
        let target = match requests.recv_timeout(Duration::from_millis(250)) {
            Ok(target) => target,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                client.service()?;
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        let result = collect(&target, |key, revision| {
            client.read(&key.0, &key.1, revision)
        })?;
        if results.send(Ok((target, result))).is_err() {
            break;
        }
    }
    Ok(())
}

#[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
pub(super) fn install(pin: PathBuf, cx: &mut App) {
    match Channel::launch(move || open(&pin)) {
        Ok(channel) => channel.install(None, cx),
        Err(_) => failed(None, cx),
    }
}

pub(super) struct Channel {
    send: SyncSender<Arc<Target>>,
    receive: mpsc::Receiver<Export>,
    guard: Option<spaceport_rex_client::ssh::Guard>,
}

impl Channel {
    pub(super) fn start(client: Screens) -> Result<Self> {
        Self::launch(move || Ok(client))
    }

    fn launch(connect: impl FnOnce() -> Result<Screens> + Send + 'static) -> Result<Self> {
        let (send, requests) = mpsc::sync_channel(1);
        let (results, receive) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("rex-screens".into())
            .spawn(move || {
                if let Err(e) = connect().and_then(|client| sample(client, requests, &results)) {
                    let _ = results.send(Err(e));
                }
            })?;
        Ok(Self {
            send,
            receive,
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
            guard: _guard,
        } = self;
        let mut pending: Option<Arc<Target>> = None;
        // Requests sent whose answers have not come back, and ticks the
        // channel has gone without answering while one is outstanding. A
        // target change or a full request queue must not stop the count: the
        // worker still owns an unanswered export either way. A stream that
        // stops answering stops being live at the budget below.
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
                let target = monitor.preview_target(cx);
                if pending.as_deref() != target.as_ref() {
                    pending = None;
                }
                match receive.try_recv() {
                    Ok(export) => {
                        let (requested, result) = export?;
                        *attempt = 0;
                        outstanding = outstanding.saturating_sub(1);
                        waiting = 0;
                        if pending
                            .as_ref()
                            .is_some_and(|request| Arc::ptr_eq(request, &requested))
                            && let Some(monitor) = Monitor::find_mut(device, cx)
                        {
                            pending = None;
                            monitor.screens = result.unwrap_or_else(|| Samples {
                                health: Some(Health::Connecting),
                                ..Samples::default()
                            });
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
                    && let Some(target) = target
                {
                    let request = Arc::new(target);
                    if send.try_send(request.clone()).is_ok() {
                        pending = Some(request);
                        outstanding = outstanding.saturating_add(1);
                    }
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
