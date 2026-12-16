// ABOUTME: Sample only the selected Rex tab on a separate, authenticated control channel.
// ABOUTME: Discard late replies and keep screen exports out of the roster and CLI.
use super::*;
use crate::rex::{Health, Key, panes::Samples};
use control::Screens;
use std::sync::Arc;
#[cfg(test)]
mod tests;

type Target = (u64, Vec<Key>);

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
    let (revision, keys) = request.as_ref();
    let mut cells = 0;
    let mut samples = Samples {
        health: Some(Health::Live),
        revision: *revision,
        ..Samples::default()
    };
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
                samples.frames.insert(key.clone(), Arc::new(frame));
            }
            Ok(_) | Err(Error::Truncated | Error::TooLarge) => {
                samples.unavailable.insert(key.clone());
            }
            Err(Error::Control(control::Error::Moving)) => return Ok(None),
            Err(error) => return Err(error),
        }
    }
    Ok(Some(samples))
}

fn sample(
    mut client: Screens,
    requests: mpsc::Receiver<Arc<Target>>,
    results: SyncSender<(Arc<Target>, Option<Samples>)>,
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
        if results.send((target, result)).is_err() {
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
    receive: mpsc::Receiver<(Arc<Target>, Option<Samples>)>,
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
                if let Err(e) = connect().and_then(|client| sample(client, requests, results)) {
                    tracing::warn!(reason=%e,"Rex screen channel ended");
                }
            })?;
        Ok(Self { send, receive })
    }

    pub(super) fn install(self, host: Option<String>, cx: &mut App) {
        let device = host.clone();
        let Self { send, receive } = self;
        let timer = cx.background_executor().clone();
        let task = cx.spawn(async move |cx| {
            let mut pending: Option<Arc<Target>> = None;
            loop {
                timer.timer(Duration::from_millis(100)).await;
                let keep = cx.update(|cx| {
                    let Some(monitor) = Monitor::find(device.as_deref(), cx) else {
                        return false;
                    };
                    if !matches!(monitor.health, Health::Connecting | Health::Live) {
                        return false;
                    }
                    let target = monitor.preview_target(cx);
                    if pending.as_deref() != target.as_ref() {
                        pending = None;
                    }
                    match receive.try_recv() {
                        Ok((requested, result)) => {
                            if pending
                                .as_ref()
                                .is_some_and(|request| Arc::ptr_eq(request, &requested))
                                && let Some(monitor) = Monitor::find_mut(device.as_deref(), cx)
                            {
                                pending = None;
                                monitor.screens = result.unwrap_or_else(|| Samples {
                                    health: Some(Health::Connecting),
                                    ..Samples::default()
                                });
                            }
                        }
                        Err(TryRecvError::Disconnected) => {
                            failed(device.as_deref(), cx);
                            return false;
                        }
                        Err(TryRecvError::Empty) => {}
                    }
                    if pending.is_none()
                        && let Some(target) = target
                    {
                        let request = Arc::new(target);
                        if send.try_send(request.clone()).is_ok() {
                            pending = Some(request);
                        }
                    }
                    true
                });
                if !keep {
                    break;
                }
            }
        });
        if let Some(monitor) = Monitor::find_mut(host.as_deref(), cx) {
            monitor.screens.health = Some(Health::Connecting);
            monitor.tasks.push(task);
        }
    }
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
