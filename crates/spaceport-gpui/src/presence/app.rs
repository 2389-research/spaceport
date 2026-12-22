//! The publisher's runtime wiring: one worker thread owns the signing, the
//! local directory writes, the constellation endpoint and both polls, a config
//! watcher keeps the switch and peer list current, and a foreground task hands
//! the worker the counts the windows' snapshots hold. The UI thread only
//! copies counts, reads the prepared snapshot and flips a switch; no file or
//! network operation runs on it.
use super::{
    KEY_FILE, PeersView, SHARE_DIR,
    cadence::{self, Due, Schedule},
    counts,
    peers::{self, PeerHistory, PeersPoll, Tick},
    publisher::Publisher,
};
use crate::{SpaceportWindow, worker_stop::Stop};
use gpui::{App, Global};
use spaceport_client::{ConnectTarget, LocalNetworkAccess};
use spaceport_constellation::{Bind, EndpointAddr, Options, PeerDirectory, RelayMode};
use spaceport_control_protocol::presence::{Counts, Directory, InstanceKey, Poll, RecordDirectory};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// How often the worker looks at the switch and the counts. The publisher
/// itself bounds how often that becomes a write, the local directory is polled
/// each tick, and the Local Network probe and configured peers run on the
/// slower [`Schedule`] cadence.
const TICK: Duration = Duration::from_secs(1);
/// How often the counts are read from the windows' snapshots.
const COUNT_TICK: Duration = Duration::from_secs(1);

/// What the UI thread shares with the publisher worker.
struct Shared {
    state: Mutex<State>,
}

#[derive(Clone, Debug, Default)]
struct Desired {
    counts: Counts,
    enabled: bool,
    peers: Vec<String>,
}

#[derive(Default)]
struct State {
    desired: Desired,
    view: Option<PeersView>,
}

impl Shared {
    fn new(enabled: bool, peers: Vec<String>) -> Self {
        Self {
            state: Mutex::new(State {
                desired: Desired {
                    counts: Counts::default(),
                    enabled,
                    peers,
                },
                view: None,
            }),
        }
    }

    fn set_settings(&self, settings: Settings) {
        let mut state = self.lock();
        state.desired.enabled = settings.enabled;
        state.desired.peers = settings.peers;
    }

    fn set_counts(&self, counts: Counts) {
        self.lock().desired.counts = counts;
    }

    fn set_view(&self, view: PeersView) {
        self.lock().view = Some(view);
    }

    fn desired(&self) -> Desired {
        self.lock().desired.clone()
    }

    #[allow(
        dead_code,
        reason = "2026-12-22: the Settings Sharing page reads this in the next g1257 slice"
    )]
    fn view(&self) -> Option<PeersView> {
        self.lock().view.clone()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The part of Spaceport's settings the presence worker follows.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Settings {
    enabled: bool,
    peers: Vec<String>,
}

fn settings_of(config: crate::config::Config) -> Settings {
    Settings {
        enabled: config.share_enabled,
        peers: config.share_peers,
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

/// The constellation endpoint this worker owns while sharing is on, with the
/// ticket texts it was bound for so a config edit rebinds it once.
struct BoundPeer {
    directory: PeerDirectory,
    source: Vec<String>,
    ticket: String,
}

impl BoundPeer {
    fn bind(
        source: Vec<String>,
        endpoints: Vec<EndpointAddr>,
    ) -> Result<Self, spaceport_constellation::Error> {
        let directory = PeerDirectory::bind(Options {
            bind: Bind::Any,
            peers: endpoints,
            relay_mode: RelayMode::Disabled,
        })?;
        let ticket = peers::bound_ticket(&directory.ticket());
        Ok(Self {
            directory,
            source,
            ticket,
        })
    }
}

/// The parseable explicit tickets among `texts`; an invalid ticket is logged
/// and left out so the others still poll.
fn parse_peers(texts: &[String]) -> Vec<EndpointAddr> {
    let mut peers = Vec::new();
    for text in texts {
        match spaceport_constellation::parse_ticket(text) {
            Ok(addr) => peers.push(addr),
            Err(error) => tracing::warn!(%error, "Ignoring an invalid share_peers ticket"),
        }
    }
    peers
}

/// One worker's state: the publisher, the local share directory, the bound
/// peer endpoint and the history the snapshot merge continues from.
struct Runtime {
    bind_failed: Option<Vec<String>>,
    bound: Option<BoundPeer>,
    configured: usize,
    connectivity: LocalNetworkAccess,
    history: PeerHistory,
    instance: InstanceKey,
    last_error: Option<String>,
    local: RecordDirectory,
    peer_poll: PeersPoll,
    publisher: Publisher,
    schedule: Schedule,
}

impl Runtime {
    fn new(root: &Path, key_path: &Path) -> Self {
        Self {
            bind_failed: None,
            bound: None,
            configured: 0,
            connectivity: LocalNetworkAccess::Allowed,
            history: PeerHistory::default(),
            instance: InstanceKey::from_bytes([0; 32]),
            last_error: None,
            local: RecordDirectory::in_directory(root),
            peer_poll: PeersPoll::Unconfigured,
            publisher: Publisher::new(root, key_path),
            schedule: Schedule::default(),
        }
    }

    fn tick(&mut self, desired: &Desired, now: u64) -> PeersView {
        if !desired.enabled {
            self.withdraw();
            self.schedule.reset();
            self.connectivity = LocalNetworkAccess::Allowed;
            self.peer_poll = PeersPoll::Unconfigured;
            let local = Poll::default();
            return peers::snapshot(
                &mut self.history,
                &Tick {
                    connectivity: LocalNetworkAccess::Allowed,
                    instance: self.instance,
                    local: &local,
                    now,
                    peers: PeersPoll::Unconfigured,
                    sharing: false,
                    ticket: None,
                },
            );
        }
        let due = self.schedule.begin_tick();
        let connectivity = cadence::connectivity(
            &mut self.connectivity,
            due.peers,
            spaceport_client::local_network_access,
        );
        self.ensure_bound(desired, &due);
        self.publish(desired, now);
        let local = self.poll_local(now);
        if due.peers {
            self.peer_poll = self.poll_peers(connectivity, now);
        } else if self.configured == 0 {
            self.peer_poll = PeersPoll::Unconfigured;
        }
        let ticket = self.bound.as_ref().map(|bound| bound.ticket.clone());
        peers::snapshot(
            &mut self.history,
            &Tick {
                connectivity,
                instance: self.instance,
                local: &local,
                now,
                peers: self.peer_poll.clone(),
                sharing: true,
                ticket,
            },
        )
    }

    /// Binds the endpoint for the current peer list, or rebinds it once when
    /// the list changed. An endpoint with zero peers still binds so this
    /// launch has a ticket to copy. A failed bind waits on the schedule before
    /// building another runtime.
    fn ensure_bound(&mut self, desired: &Desired, due: &Due) {
        if self
            .bound
            .as_ref()
            .is_some_and(|bound| bound.source == desired.peers)
        {
            return;
        }
        let same_failed_source =
            self.bound.is_none() && self.bind_failed.as_ref() == Some(&desired.peers);
        if same_failed_source && !due.bind {
            return;
        }
        if self.bound.is_some() {
            self.withdraw_peer();
        }
        let changed = !same_failed_source;
        if changed {
            self.schedule.bind_changed();
        }
        let endpoints = parse_peers(&desired.peers);
        self.configured = endpoints.len();
        match BoundPeer::bind(desired.peers.clone(), endpoints) {
            Ok(bound) => {
                self.bound = Some(bound);
                self.bind_failed = None;
                self.schedule.bind_succeeded();
                if !due.peers {
                    self.peer_poll = PeersPoll::Unconfigured;
                    self.schedule.peer_poll_soon();
                }
            }
            Err(error) => {
                self.bind_failed = Some(desired.peers.clone());
                self.schedule.bind_failed();
                if changed && !due.peers {
                    self.peer_poll = PeersPoll::Unconfigured;
                    self.schedule.peer_poll_soon();
                }
                self.note_error(format!("Cannot bind the constellation endpoint: {error}"));
            }
        }
    }

    fn publish(&mut self, desired: &Desired, now: u64) {
        match self.publisher.tick(true, desired.counts, now) {
            Ok(_) => {
                if let Some(record) = self.publisher.record() {
                    self.instance = record.presence().instance;
                    if let Some(bound) = &self.bound
                        && let Err(error) = bound.directory.publish(&record)
                    {
                        self.note_error(format!(
                            "Cannot publish the constellation record: {error}"
                        ));
                    }
                }
            }
            Err(error) => self.note_error(format!("Cannot publish the presence record: {error}")),
        }
    }

    fn poll_local(&mut self, now: u64) -> Poll {
        let polled = self.local.poll(now);
        match polled {
            Ok(poll) => poll,
            Err(error) => {
                self.note_error(format!("Cannot poll the presence directory: {error}"));
                Poll::default()
            }
        }
    }

    fn poll_peers(&mut self, connectivity: LocalNetworkAccess, now: u64) -> PeersPoll {
        if self.configured == 0 {
            return PeersPoll::Unconfigured;
        }
        if !peers::peer_poll_allowed(connectivity) {
            return PeersPoll::Denied;
        }
        let polled = match &self.bound {
            Some(bound) => bound.directory.poll(now),
            None => return PeersPoll::Unreachable(self.configured),
        };
        if let Err(error) = &polled {
            self.note_error(format!("Cannot poll constellation peers: {error}"));
        }
        peers::peers_poll(polled, self.configured)
    }

    /// Makes this worker's last record and endpoint say nothing: the local
    /// record is withdrawn, the peer record is withdrawn, and the endpoint is
    /// dropped on this worker thread.
    fn withdraw(&mut self) {
        let record = self.publisher.record();
        if let Err(error) = self.publisher.withdraw() {
            self.note_error(format!("Cannot withdraw the presence record: {error}"));
        }
        self.withdraw_peer_record(record);
    }

    /// Drops the bound endpoint, withdrawing its record first when one stands.
    fn withdraw_peer(&mut self) {
        let record = self.publisher.record();
        self.withdraw_peer_record(record);
    }

    fn withdraw_peer_record(
        &mut self,
        record: Option<spaceport_control_protocol::presence::PresenceRecord>,
    ) {
        if let (Some(bound), Some(record)) = (&self.bound, record)
            && let Err(error) = bound.directory.withdraw(record.presence().instance)
        {
            self.note_error(format!("Cannot withdraw the constellation record: {error}"));
        }
        self.bind_failed = None;
        self.bound = None;
        self.configured = 0;
        self.peer_poll = PeersPoll::Unconfigured;
    }

    fn note_error(&mut self, message: String) {
        if self.last_error.as_deref() != Some(message.as_str()) {
            tracing::warn!("{message}");
            self.last_error = Some(message);
        }
    }
}

fn run(shared: &Shared, stop: &Stop, root: &Path, key_path: &Path) {
    let mut runtime = Runtime::new(root, key_path);
    loop {
        let desired = shared.desired();
        let view = runtime.tick(&desired, now());
        shared.set_view(view);
        let due = Instant::now() + TICK;
        if !stop.wait(due) {
            break;
        }
    }
    runtime.withdraw();
}

/// Unix seconds now: the moment a record is issued at and a poll is judged at.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Starts publishing this instance's presence record while `share_enabled` is
/// on, follows later edits of the setting and peer list, feeds counts from the
/// windows' snapshots, and withdraws the record on quit.
pub(crate) fn install(share_enabled: bool, share_peers: Vec<String>, cx: &mut App) {
    let Some(state) = crate::preferences::state_dir() else {
        tracing::warn!("Cannot locate the presence state directory");
        return;
    };
    let shared = Arc::new(Shared::new(share_enabled, share_peers));
    let worker = Worker::start(
        Arc::clone(&shared),
        state.join(SHARE_DIR),
        state.join(KEY_FILE),
    );
    cx.set_global(Presence {
        shared: Arc::clone(&shared),
        worker,
    });
    crate::config::watch::follow(cx, "presence", settings_of, set_settings).detach();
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

fn set_settings(cx: &mut App, settings: Settings) {
    if let Some(presence) = cx.try_global::<Presence>() {
        presence.shared.set_settings(settings);
    }
}

/// The latest peer-claim snapshot, shared with the Settings Sharing page.
#[allow(
    dead_code,
    reason = "2026-12-22: the Settings Sharing page calls this in the next g1257 slice"
)]
pub(super) fn peers_view(cx: &App) -> Option<PeersView> {
    cx.try_global::<Presence>()
        .and_then(|presence| presence.shared.view())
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
