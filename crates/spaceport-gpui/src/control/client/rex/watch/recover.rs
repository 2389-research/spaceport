// ABOUTME: Recover a saved device the app does not hold: its session, its rosters and its curve.
// ABOUTME: Drive the runtime's supervisor on a thread that sleeps, so a watch recovers with no window.

use crate::rex::Observation;
use crate::rex::doctor;
use crate::rex::fleet::Device as Row;
use crate::rex::hosts::{self, Host};
use spaceport_control_protocol::protocol::rex::Failure;
use spaceport_rex_client::Error;
use spaceport_rex_client::control::{self, Observed, Visibility};
use spaceport_rex_client::device::{self, Target};
use spaceport_rex_client::ssh::Guard;
use spaceport_rex_runtime::device::DeviceKey;
use spaceport_rex_runtime::epoch::Epoch;
use spaceport_rex_runtime::recovery::{Disposition, Schedule};
use spaceport_rex_runtime::session::Session;
use spaceport_rex_runtime::subscription::{self, Delivered, Feed};
use spaceport_rex_runtime::supervisor::{self, Clock, Reading, Step};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant, SystemTime};

/// How long a worker waits between looks at the handoff its observer fills.
/// The window takes a device's handoff every 80 ms too: one roster at a time,
/// and the newest complete one wins.
const POLL: Duration = Duration::from_millis(80);

/// Whether the watch may open `host` by itself: a saved device the user opted
/// into connecting automatically and has not disabled, whose moved address is
/// not still waiting for the app's answer. A record is saved only after it
/// verified a roster.
pub(crate) fn eligible(host: &Host) -> bool {
    host.automatic_active() && !host.unconfirmed && Target::parse(&host.target).is_some()
}

/// One saved device the watch holds: its connection record, the roster it last
/// verified, and the curve it waits on between attempts.
pub(crate) struct Recovery {
    host: Host,
    session: Session,
    observation: Option<Observation>,
}

impl Recovery {
    pub(crate) fn new(host: Host) -> Self {
        Self {
            session: Session::new(DeviceKey::new(&host.target)),
            host,
            observation: None,
        }
    }

    /// The saved device this record belongs to.
    pub(crate) fn host(&self) -> &Host {
        &self.host
    }

    /// The row the watch prints: the connection record and the roster it last
    /// verified, with the diagnosis that stopped the device when one did.
    pub(crate) fn row(&self) -> Row {
        Row::of(
            Some(self.host.target.clone()),
            self.session.health(),
            self.session.failure(),
            self.observation.as_ref(),
        )
    }

    /// The device's channel is opening now: the curve moves on, and any wait
    /// it had is the attempt's own.
    pub(crate) fn attempting(&mut self) {
        self.session.attempting();
    }

    /// A connection opened under `epoch` and verified its first roster.
    pub(crate) fn live(&mut self, epoch: Epoch, roster: Observation) {
        self.session.connect(epoch);
        self.observation = Some(roster);
        self.session.verified();
    }

    /// A complete roster arrived on the connection this device holds: the
    /// roster stands, and the curve starts over.
    pub(crate) fn roster(&mut self, roster: Observation) {
        self.observation = Some(roster);
        self.session.verified();
    }

    /// The connection ended with `failure`: what the retry rule says follows.
    pub(crate) fn ended(&mut self, failure: Failure) -> Disposition {
        self.session.ended(failure)
    }

    /// Whether a wait is armed for the next attempt: the device is retrying
    /// and no person has to settle it first.
    pub(crate) fn waiting(&self) -> bool {
        self.session.schedule().waiting()
    }

    /// The schedule the runtime's supervisor reads.
    pub(crate) fn schedule_mut(&mut self) -> &mut Schedule {
        self.session.schedule_mut()
    }
}

/// The rest of one verified connection: each complete roster after the first,
/// until the diagnosis that ended it. `None` says the caller asked it to stop.
pub(crate) trait Connection {
    fn next(&mut self, stop: &AtomicBool) -> Option<Result<Observation, Failure>>;
}

/// What one attempt at a saved device produced.
pub(crate) enum Attempt {
    /// A verified connection: the generation the runtime minted, the roster it
    /// verified with, and the rest of its rosters until it ends.
    Live {
        epoch: Epoch,
        first: Box<Observation>,
        connection: Box<dyn Connection>,
    },
    /// The diagnosis that ended the attempt before any roster stood.
    Failed(Failure),
}

/// Opens one connection to a saved device, checking the saved identity before
/// anything is read from it. `None` says the caller asked it to stop before
/// anything was opened.
pub(crate) trait Opener {
    fn open(&mut self, host: &Host, stop: &AtomicBool) -> Option<Attempt>;
}

/// Waits out a device's armed wait on the runtime's curve. True when the wait
/// is due and the device is to be opened again; false when the wait stopped or
/// the caller asked the driver to stop.
pub(crate) fn wait(schedule: &mut Schedule, clock: &mut dyn Clock, stop: &AtomicBool) -> bool {
    if !supervisor::arm(schedule) {
        return false;
    }
    let mut due = false;
    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        match supervisor::step(schedule, clock.wait()) {
            Step::Wait => {}
            Step::Open => {
                due = true;
                break;
            }
            Step::Stop => break,
        }
    }
    schedule.disarm();
    due
}

/// Drives one saved device: opens it, reports every row it passes through, and
/// waits out the runtime's curve before opening it again after a loss. A
/// device whose end is `Review` stops here and is never tried again, and
/// nothing is replayed.
pub(crate) fn drive(
    host: Host,
    opener: &mut dyn Opener,
    clock: &mut dyn Clock,
    stop: &AtomicBool,
    report: &mut dyn FnMut(Row),
) {
    let mut recovery = Recovery::new(host);
    loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        recovery.attempting();
        report(recovery.row());
        let Some(attempt) = opener.open(recovery.host(), stop) else {
            return;
        };
        let failure = match attempt {
            Attempt::Live {
                epoch,
                first,
                mut connection,
            } => {
                recovery.live(epoch, *first);
                report(recovery.row());
                loop {
                    match connection.next(stop) {
                        Some(Ok(roster)) => {
                            recovery.roster(roster);
                            report(recovery.row());
                        }
                        Some(Err(failure)) => break failure,
                        None => return,
                    }
                }
            }
            Attempt::Failed(failure) => failure,
        };
        let disposition = recovery.ended(failure);
        report(recovery.row());
        if disposition == Disposition::Review || !recovery.waiting() {
            return;
        }
        if !wait(recovery.schedule_mut(), clock, stop) {
            return;
        }
    }
}

/// The real clock a recovery thread waits on: one reading each supervisor
/// tick, with whether the machine slept or its network changed since the last
/// one, as the window's adapter reports them.
pub(crate) struct Ticker {
    sleep: spaceport_client::SleepClock,
    network: spaceport_endpoint::NetworkChanges,
}

impl Ticker {
    pub(crate) fn new() -> Self {
        Self {
            sleep: spaceport_client::SleepClock::now(),
            network: spaceport_endpoint::network_changes(),
        }
    }
}

impl Clock for Ticker {
    fn wait(&mut self) -> Reading {
        std::thread::sleep(supervisor::TICK);
        let at = Instant::now();
        let slept = self.sleep.woke(at, SystemTime::now());
        let changes = spaceport_endpoint::network_changes();
        let moved = changes != self.network;
        self.network = changes;
        Reading { at, slept, moved }
    }
}

/// The opener a windowless watch uses: one verified connection to the saved
/// address, then the control stream until it ends. No screen channel, input
/// attachment or saved record is opened or written.
pub(crate) struct Live;

impl Opener for Live {
    fn open(&mut self, host: &Host, stop: &AtomicBool) -> Option<Attempt> {
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        let owner = Arc::new(());
        let connection = match device::connect_pending(&host.target, Arc::downgrade(&owner)) {
            Ok(connection) => connection,
            Err(error) => return Some(Attempt::Failed(doctor::failure(&error))),
        };
        let device::Connection {
            guard,
            observer,
            pin,
            screens,
        } = connection;
        // This watch only reads the roster: the screen channel is never used.
        drop(screens);
        // The record saved for the device must still be the server that
        // answered. A changed identity is the user's to settle, and the record
        // is never rewritten here.
        if host.verify(&pin).is_err() {
            return Some(Attempt::Failed(Failure::ChangedIdentity));
        }
        let (epoch, publish, feed) =
            subscription::open::<Observation, Error>(DeviceKey::new(&host.target));
        let observer = std::thread::Builder::new()
            .name("rex-watch-observer".into())
            .spawn(move || {
                let result = control::observe_with(
                    observer,
                    &pin,
                    || Visibility::Hidden,
                    |observed| {
                        let Observed::Settled(roster) = observed else {
                            return Ok(true);
                        };
                        let roster = Observation::prepare(roster)?;
                        publish
                            .publish(Delivered::Roster(roster))
                            .map_err(|_| Error::Disconnected)?;
                        Ok(true)
                    },
                );
                if let Err(error) = result {
                    let _ = publish.publish(Delivered::Ended(error));
                }
            });
        if observer.is_err() {
            return Some(Attempt::Failed(Failure::Unreachable));
        }
        let first = match feed.first() {
            Some(Delivered::Roster(first)) => first,
            Some(Delivered::Ended(error)) => {
                return Some(Attempt::Failed(doctor::failure(&error)));
            }
            None => return Some(Attempt::Failed(Failure::Unreachable)),
        };
        if guard.activate().is_err() {
            return Some(Attempt::Failed(Failure::Unreachable));
        }
        Some(Attempt::Live {
            epoch,
            first: Box::new(first),
            connection: Box::new(LiveLink {
                feed,
                _guard: guard,
                _owner: owner,
            }),
        })
    }
}

/// One verified connection the watch follows: the handoff its observer fills,
/// and the guard that keeps its streams alive until this is dropped.
struct LiveLink {
    feed: Feed<Observation, Error>,
    /// Held only so its drop cancels the streams this connection opened.
    _guard: Guard,
    _owner: Arc<()>,
}

impl Connection for LiveLink {
    fn next(&mut self, stop: &AtomicBool) -> Option<Result<Observation, Failure>> {
        loop {
            if let Some(delivered) = self.feed.latest() {
                return Some(match delivered {
                    Delivered::Roster(roster) => Ok(roster),
                    Delivered::Ended(error) => Err(doctor::failure(&error)),
                });
            }
            // An observer that dropped after its last roster leaves the handoff
            // empty and closed: the connection is over. Take once more before
            // deciding, so a final complete roster is not synthesized over.
            if self.feed.closed() {
                return Some(match self.feed.latest() {
                    Some(Delivered::Roster(roster)) => Ok(roster),
                    Some(Delivered::Ended(error)) => Err(doctor::failure(&error)),
                    None => Err(Failure::Unreachable),
                });
            }
            if stop.load(Ordering::Relaxed) {
                return None;
            }
            std::thread::sleep(POLL);
        }
    }
}

/// What a device's worker reports to the watch: a row to print, or that it
/// has stopped for good.
enum Update {
    Row(Row),
    Stopped { target: String },
}

/// The saved devices a watch recovers: one worker thread per eligible device
/// the app does not hold.
pub(crate) struct Recovering {
    saved: Vec<Host>,
    rows: BTreeMap<String, Row>,
    workers: BTreeMap<String, Arc<AtomicBool>>,
    /// Devices whose worker stopped for good (a review or no wait to keep):
    /// this run does not open them again.
    done: BTreeSet<String>,
    /// Devices whose worker stopped because the app took the device over:
    /// their stop is not final, so a later release recovers them again.
    released: BTreeSet<String>,
    send: mpsc::Sender<Update>,
    receive: mpsc::Receiver<Update>,
}

impl Recovering {
    /// Reads the saved device catalog. A catalog that cannot be read recovers
    /// nothing: this watch has no device it may open by itself.
    pub(crate) fn load() -> Self {
        Self::from_hosts(hosts::load().unwrap_or_default())
    }

    /// A recovery set over the saved devices `hosts` names, so a test drives
    /// the watch over a catalog it named and never the machine's own.
    pub(crate) fn from_hosts(saved: Vec<Host>) -> Self {
        let (send, receive) = mpsc::channel();
        Self {
            saved,
            rows: BTreeMap::new(),
            workers: BTreeMap::new(),
            done: BTreeSet::new(),
            released: BTreeSet::new(),
            send,
            receive,
        }
    }

    /// No device to recover: the watch reads only the app's fleet.
    #[cfg(test)]
    pub(crate) fn none() -> Self {
        Self::from_hosts(Vec::new())
    }

    /// Whether any device is recovering: while one is, the watch asks the app
    /// to park only briefly, so the device's rows print as they change.
    pub(crate) fn recovering(&self) -> bool {
        !self.workers.is_empty()
    }

    /// Brings the recovering set in line with the devices the app holds: opens
    /// each eligible saved device the app does not hold and this run has not
    /// stopped, and lets go of one the app has taken over.
    pub(crate) fn reconcile(&mut self, held: &BTreeSet<String>) {
        let released: Vec<String> = self
            .workers
            .keys()
            .filter(|target| held.contains(*target))
            .cloned()
            .collect();
        for target in released {
            if let Some(stop) = self.workers.remove(&target) {
                stop.store(true, Ordering::Relaxed);
            }
            self.rows.remove(&target);
            self.done.remove(&target);
            self.released.insert(target);
        }
        for host in &self.saved {
            let target = &host.target;
            if !eligible(host)
                || held.contains(target)
                || self.workers.contains_key(target)
                || self.done.contains(target)
            {
                continue;
            }
            let stop = Arc::new(AtomicBool::new(false));
            let send = self.send.clone();
            let device = host.clone();
            let target = target.clone();
            let stopped = target.clone();
            let flag = Arc::clone(&stop);
            let spawned = std::thread::Builder::new()
                .name("rex-watch-device".into())
                .spawn(move || {
                    let mut opener = Live;
                    let mut clock = Ticker::new();
                    drive(device, &mut opener, &mut clock, &flag, &mut |row| {
                        let _ = send.send(Update::Row(row));
                    });
                    let _ = send.send(Update::Stopped { target: stopped });
                });
            if spawned.is_ok() {
                self.workers.insert(target, stop);
            }
        }
    }

    /// Takes every update the recovery workers reported since the last wake.
    pub(crate) fn drain(&mut self) {
        while let Ok(update) = self.receive.try_recv() {
            match update {
                Update::Row(row) => {
                    if let Some(target) = row.target.clone() {
                        // A worker already released for the app's sake may
                        // still report the row it held: the app's row is the
                        // one printed for that device now.
                        if self.released.contains(&target) {
                            continue;
                        }
                        self.rows.insert(target, row);
                    }
                }
                Update::Stopped { target } => {
                    // A worker the watch released stops for the app's sake,
                    // not for good: the device is recovered again when the
                    // app lets it go.
                    if self.released.remove(&target) {
                        continue;
                    }
                    self.workers.remove(&target);
                    self.done.insert(target);
                }
            }
        }
    }

    /// The rows of the devices this watch recovers, ordered by saved target.
    pub(crate) fn rows(&self) -> impl Iterator<Item = &Row> {
        self.rows.values()
    }
}

impl Drop for Recovering {
    /// Tells every recovery worker to let its device go. A worker lets go at
    /// its next check — between attempts, while its connection is drained, or
    /// after its wait — and a setup already in flight ends at its own deadline
    /// or when the CLI process exits right after this watch does.
    fn drop(&mut self) {
        for stop in self.workers.values() {
            stop.store(true, Ordering::Relaxed);
        }
    }
}
