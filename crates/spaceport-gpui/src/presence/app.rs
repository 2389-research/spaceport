//! The publisher's runtime wiring: one worker thread owns the signing and the
//! directory writes, a config watcher keeps the switch current, and a
//! foreground task hands the worker the counts the windows' snapshots hold.
//! The UI thread only copies counts and flips a flag; no file operation runs
//! on it.
use super::{KEY_FILE, SHARE_DIR, counts, publisher::Publisher};
use crate::{SpaceportWindow, worker_stop::Stop};
use gpui::{App, Global};
use spaceport_client::ConnectTarget;
use spaceport_control_protocol::presence::Counts;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// How often the worker looks at the switch and the counts. The publisher
/// itself bounds how often that becomes a write.
const TICK: Duration = Duration::from_secs(1);
/// How often the counts are read from the windows' snapshots.
const COUNT_TICK: Duration = Duration::from_secs(1);

/// What the UI thread shares with the publisher worker.
struct Shared {
    desired: Mutex<Desired>,
}

#[derive(Clone, Copy, Default)]
struct Desired {
    enabled: bool,
    counts: Counts,
}

impl Shared {
    fn new(enabled: bool) -> Self {
        Self {
            desired: Mutex::new(Desired {
                enabled,
                counts: Counts::default(),
            }),
        }
    }

    fn set_enabled(&self, enabled: bool) {
        self.lock().enabled = enabled;
    }

    fn set_counts(&self, counts: Counts) {
        self.lock().counts = counts;
    }

    fn snapshot(&self) -> (bool, Counts) {
        let desired = self.lock();
        (desired.enabled, desired.counts)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Desired> {
        self.desired.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The app-wide presence publisher, owned by the app so every window shares
/// one key, one record and one worker.
struct Presence {
    shared: Arc<Shared>,
    worker: Option<Worker>,
}

impl Global for Presence {}

/// The publisher's worker thread. Dropping it stops the worker without
/// joining; [`Self::finish`] does the join off the UI thread at quit.
struct Worker {
    stop: Arc<Stop>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn start(shared: Arc<Shared>, root: PathBuf, key_path: PathBuf) -> Option<Self> {
        let stop = Arc::new(Stop::default());
        let worker_stop = Arc::clone(&stop);
        let spawned = thread::Builder::new()
            .name("spaceport-presence".into())
            .spawn(move || run(&shared, &worker_stop, &root, &key_path));
        match spawned {
            Ok(thread) => Some(Self {
                stop,
                thread: Some(thread),
            }),
            Err(error) => {
                tracing::warn!(%error, "could not start the presence publisher");
                None
            }
        }
    }

    /// Stops the worker and waits for its last withdraw. Call off the UI thread.
    fn finish(mut self) {
        self.stop.stop();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.stop();
    }
}

fn run(shared: &Shared, stop: &Stop, root: &Path, key_path: &Path) {
    let mut publisher = Publisher::new(root, key_path);
    let mut last_error: Option<String> = None;
    loop {
        let (enabled, counts) = shared.snapshot();
        match publisher.tick(enabled, counts, now()) {
            Ok(_) => last_error = None,
            Err(error) => {
                let text = error.to_string();
                if last_error.as_deref() != Some(text.as_str()) {
                    tracing::warn!(error = ?error, "Cannot publish the presence record");
                    last_error = Some(text);
                }
            }
        }
        let due = Instant::now() + TICK;
        if !stop.wait(due) {
            break;
        }
    }
    if let Err(error) = publisher.withdraw() {
        tracing::warn!(error = ?error, "Cannot withdraw the presence record");
    }
}

/// Unix seconds now: the moment a record is issued at.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Starts publishing this instance's presence record while `share_enabled` is
/// on, follows later edits of the setting, feeds counts from the windows'
/// snapshots, and withdraws the record on quit.
pub(crate) fn install(startup: bool, cx: &mut App) {
    let Some(state) = crate::preferences::state_dir() else {
        tracing::warn!("Cannot locate the presence state directory");
        return;
    };
    let shared = Arc::new(Shared::new(startup));
    let worker = Worker::start(
        Arc::clone(&shared),
        state.join(SHARE_DIR),
        state.join(KEY_FILE),
    );
    cx.set_global(Presence {
        shared: Arc::clone(&shared),
        worker,
    });
    crate::config::watch::follow(cx, "presence", |config| config.share_enabled, set_enabled)
        .detach();
    cx.on_app_quit(|cx| {
        let worker = cx.global_mut::<Presence>().worker.take();
        cx.background_executor().spawn(async move {
            if let Some(worker) = worker {
                worker.finish();
            }
        })
    })
    .detach();
    let executor = cx.background_executor().clone();
    cx.spawn(async move |cx| {
        loop {
            executor.timer(COUNT_TICK).await;
            let counts = cx.update(app_counts);
            shared.set_counts(counts);
        }
    })
    .detach();
}

fn set_enabled(cx: &mut App, enabled: bool) {
    if let Some(presence) = cx.try_global::<Presence>() {
        presence.shared.set_enabled(enabled);
    }
}

/// The counts every main window's connected Herdr 1 hosts hold now, each
/// distinct endpoint counted once even when two windows show it. A disabled or
/// disconnected host's retained snapshot counts nothing.
pub(super) fn app_counts(cx: &mut App) -> Counts {
    let mut seen: Vec<(String, ConnectTarget)> = Vec::new();
    let mut total = Counts::default();
    for handle in cx.windows() {
        let Some(handle) = handle.downcast::<SpaceportWindow>() else {
            continue;
        };
        let listed: Vec<(String, ConnectTarget, Counts)> = handle
            .read_with(cx, |view, _| {
                view.endpoints
                    .iter()
                    .filter_map(|endpoint| {
                        if !endpoint.enabled() || !endpoint.live().status.is_connected() {
                            return None;
                        }
                        let snapshot = endpoint.live().snapshot.as_deref()?;
                        Some((
                            endpoint.id.clone(),
                            endpoint.connection.target.clone(),
                            counts::of(snapshot),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
        for (id, target, found) in listed {
            let key = (id, target);
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            counts::add(&mut total, found);
        }
    }
    total
}
